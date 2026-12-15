use crate::ast::{Program, Statement};
use crate::diagnostic::Diagnostic;
use crate::nir::{nominal_identity, param_identity, split_type_arguments, FunctionSignature, Type};
use std::collections::{HashMap, HashSet};

#[derive(Clone, Debug, PartialEq)]
pub struct HirModule {
    pub source_name: String,
    pub program: Program,
    pub functions: Vec<FunctionSignature>,
    pub type_names: Vec<String>,
}

/// Name-resolution context for one file: its dotted path plus bare-name to
/// qualified-name aliases for imported and own-module types.
#[derive(Clone, Debug, Default)]
pub struct ModuleContext {
    pub module: String,
    pub aliases: HashMap<String, String>,
    /// Module-alias and full-module-path rewrites for qualified type names:
    /// `m` -> `app::math` for `import app.math as m`, and `app.math` ->
    /// `app::math` for `import app.math`.
    pub module_aliases: HashMap<String, String>,
    /// Every type and type-alias name declared by any file in the project, in
    /// canonical (`a::b::Name`) form. Imported names are only types when they
    /// appear here; a function imported under the same bare name must not
    /// become a phantom type.
    pub declared_types: HashSet<String>,
    /// Type-alias targets for the whole project, keyed by canonical declared
    /// name, so an alias imported from another module is transparent.
    pub alias_targets: HashMap<String, (Vec<String>, String)>,
    /// Module paths imported by this file but not present on disk. Missing
    /// modules are tolerated until a name is used, then this lets the
    /// diagnostic name the expected file instead of only the unknown name.
    pub missing_modules: HashSet<String>,
}

pub fn analyze(
    program: &Program,
    source_name: impl Into<String>,
) -> crate::diagnostic::DiagnosticResult<HirModule> {
    analyze_module(program, source_name, &ModuleContext::default())
}

pub fn analyze_module(
    program: &Program,
    source_name: impl Into<String>,
    context: &ModuleContext,
) -> crate::diagnostic::DiagnosticResult<HirModule> {
    let type_names = declared_type_names(program);
    // Candidate spellings for "did you mean" help when a type is unknown.
    let mut known_type_candidates = type_names.clone();
    known_type_candidates.extend(context.aliases.keys().cloned());
    // Where the types declared in this file are, so a suggestion can point
    // at the declaration it means.
    let declaration_locations = declaration_locations(program);
    // Declared generic arity per bare type name, for argument validation.
    let generic_arities = program
        .statements
        .iter()
        .filter_map(declared_type_arity)
        .collect::<HashMap<_, _>>();
    let mut seen_types = HashSet::new();
    for statement in &program.statements {
        if let Some(name) = declared_type_name(statement) {
            if !seen_types.insert(name.clone()) {
                return Err(Diagnostic::error(
                    "NXL2005",
                    format!("duplicate type declaration of '{name}'"),
                    statement_span(statement),
                ));
            }
        }
        // Module 2.7 WP-C: bounds on type declarations are not enforced by
        // any code path, so accepting them silently would be a false promise.
        if let Some(declaration) = type_declaration(statement) {
            if !declaration.constraints.is_empty() {
                return Err(Diagnostic::error(
                    "NXL2014",
                    format!(
                        "generic constraints on type declaration '{}' are not supported",
                        declaration.name
                    ),
                    declaration.span,
                )
                .with_help(
                    "declare the constraint on the function that instantiates the type instead",
                ));
            }
        }
    }
    // Type alias targets keyed by declared name, so `type UserId = Int` and
    // `type Pair<T> = Box<T>` are transparent where they are written. In a
    // project, the context carries every module's aliases under canonical
    // names, so an imported alias expands too. Single-file analysis falls back
    // to the aliases declared in this program.
    let local_aliases = type_alias_targets(program);
    let declared_aliases = if context.alias_targets.is_empty() {
        &local_aliases
    } else {
        &context.alias_targets
    };
    let mut functions = Vec::new();
    for statement in &program.statements {
        let Some(function) = function_declaration(statement) else {
            continue;
        };
        let Some(name) = &function.name else {
            continue;
        };
        if functions
            .iter()
            .any(|signature: &FunctionSignature| signature.name == *name)
        {
            return Err(Diagnostic::error(
                "NXL2005",
                format!("duplicate function declaration of '{name}'"),
                function.span,
            ));
        }

        let type_parameters = function.type_parameters.clone();
        let mut seen_parameters = HashSet::new();
        for parameter in &type_parameters {
            if !seen_parameters.insert(parameter) {
                return Err(Diagnostic::error(
                    "NXL2005",
                    format!("duplicate type parameter '{parameter}' in function '{name}'"),
                    function.span,
                ));
            }
        }
        let mut parameters = Vec::with_capacity(function.parameters.len());
        let mut parameter_annotations = Vec::with_capacity(function.parameters.len());
        for parameter in &function.parameters {
            let ty = match &parameter.annotation {
                Some(annotation) => resolve_type(
                    annotation,
                    &TypeResolutionEnv {
                        known_types: &type_names,
                        aliases: &context.aliases,
                        module_aliases: &context.module_aliases,
                        generic_arities: &generic_arities,
                        params: &type_parameters,
                        declared_aliases,
                        project_declared_types: &context.declared_types,
                    },
                )
                .map_err(|error| {
                    type_diagnostic(
                        error,
                        annotation,
                        parameter.span,
                        &known_type_candidates,
                        &context.missing_modules,
                        &declaration_locations,
                    )
                })?,
                None => Type::Unknown,
            };
            parameters.push((parameter.name.clone(), ty));
            parameter_annotations.push(parameter.annotation.as_ref().map(|annotation| {
                canonicalize_type_annotation_in(
                    annotation,
                    &context.aliases,
                    &context.module_aliases,
                    &type_parameters,
                )
            }));
        }
        let mut param_names = std::collections::HashSet::new();
        for (pname, _) in &parameters {
            if !param_names.insert(pname) {
                return Err(Diagnostic::error(
                    "NXL2005",
                    format!("duplicate parameter name '{pname}' in function '{name}'"),
                    function.span,
                ));
            }
        }
        let return_type = match &function.return_type {
            Some(annotation) => resolve_type(
                annotation,
                &TypeResolutionEnv {
                    known_types: &type_names,
                    aliases: &context.aliases,
                    module_aliases: &context.module_aliases,
                    generic_arities: &generic_arities,
                    params: &type_parameters,
                    declared_aliases,
                    project_declared_types: &context.declared_types,
                },
            )
            .map_err(|error| {
                type_diagnostic(
                    error,
                    annotation,
                    // The return type is located at its own annotation when
                    // the parser recorded one.
                    function.return_type_span.unwrap_or(function.span),
                    &known_type_candidates,
                    &context.missing_modules,
                    &declaration_locations,
                )
            })?,
            None => Type::Unknown,
        };
        let return_annotation = function.return_type.as_ref().map(|annotation| {
            canonicalize_type_annotation_in(
                annotation,
                &context.aliases,
                &context.module_aliases,
                &type_parameters,
            )
        });
        functions.push(FunctionSignature {
            name: name.clone(),
            parameters,
            return_type,
            type_parameters,
            constraints: function.constraints.clone(),
            parameter_annotations,
            return_annotation,
        });
    }

    Ok(HirModule {
        source_name: source_name.into(),
        program: program.clone(),
        functions,
        type_names,
    })
}

fn function_declaration(statement: &Statement) -> Option<&crate::ast::Function> {
    match statement {
        Statement::Function(function) => Some(function),
        Statement::Export(inner) => function_declaration(inner),
        _ => None,
    }
}

fn type_declaration(statement: &Statement) -> Option<&crate::ast::TypeDeclaration> {
    match statement {
        Statement::TypeDeclaration(declaration) => Some(declaration),
        Statement::Export(inner) => type_declaration(inner),
        _ => None,
    }
}

fn declared_type_name(statement: &Statement) -> Option<String> {
    match statement {
        Statement::TypeDeclaration(declaration) => Some(declaration.name.clone()),
        Statement::TypeAlias(alias) => Some(alias.name.clone()),
        Statement::Export(inner) => declared_type_name(inner),
        _ => None,
    }
}

/// Every type and type-alias name declared at the top level of one file.
pub(crate) fn declared_type_names(program: &Program) -> Vec<String> {
    program
        .statements
        .iter()
        .filter_map(declared_type_name)
        .collect()
}

fn statement_span(statement: &Statement) -> crate::source::Span {
    match statement {
        Statement::TypeDeclaration(declaration) => declaration.span,
        Statement::TypeAlias(alias) => alias.span,
        Statement::Export(inner) => statement_span(inner),
        _ => crate::source::Span::default(),
    }
}

fn declared_type_arity(statement: &Statement) -> Option<(String, usize)> {
    match statement {
        Statement::TypeDeclaration(declaration) => {
            Some((declaration.name.clone(), declaration.type_parameters.len()))
        }
        Statement::TypeAlias(alias) => Some((alias.name.clone(), alias.type_parameters.len())),
        Statement::Export(inner) => declared_type_arity(inner),
        _ => None,
    }
}

#[derive(Debug)]
enum TypeResolveError {
    Unknown,
    Arity {
        base: String,
        expected: usize,
        found: usize,
    },
}

/// Help for an annotation that names a module which could not be loaded:
/// point at the file the import expected instead of only the unknown name.
/// Help for an annotation that names a module which could not be loaded:
/// point at the file the import expected instead of only the unknown name.
pub(crate) fn missing_module_help(
    annotation: &str,
    missing_modules: &HashSet<String>,
) -> Option<String> {
    let mut best: Option<&String> = None;
    for module in missing_modules {
        if module.is_empty() {
            continue;
        }
        let canonical = crate::project::normalize_path(module);
        let dotted = module.as_str();
        let covers = |name: &str| {
            name == canonical
                || name.starts_with(&format!("{canonical}::"))
                || name == dotted
                || name.starts_with(&format!("{dotted}."))
        };
        if covers(annotation) && best.is_none_or(|current| module.len() > current.len()) {
            best = Some(module);
        }
    }
    best.map(|module| {
        format!(
            "no module file was loaded for '{module}'; expected '{}.nxl' under the module root",
            module.replace('.', "/")
        )
    })
}

/// Where the types declared in one file are, by declared name.
fn declaration_locations(program: &Program) -> HashMap<String, crate::source::Span> {
    let mut locations = HashMap::new();
    for statement in &program.statements {
        if let Some(declaration) = type_declaration(statement) {
            locations.insert(declaration.name.clone(), declaration.span);
        }
    }
    locations
}

fn type_diagnostic(
    error: TypeResolveError,
    annotation: &str,
    span: crate::source::Span,
    candidates: &[String],
    missing_modules: &HashSet<String>,
    declaration_locations: &HashMap<String, crate::source::Span>,
) -> Box<Diagnostic> {
    match error {
        TypeResolveError::Unknown => {
            let diagnostic =
                Diagnostic::error("NXL2004", format!("unknown type '{annotation}'"), span);
            if let Some(help) = missing_module_help(annotation, missing_modules) {
                return diagnostic.with_help(help);
            }
            match crate::diagnostic::closest_name(
                annotation.trim(),
                candidates.iter().map(String::as_str),
            ) {
                Some(suggestion) => {
                    let diagnostic = diagnostic.with_help(format!("did you mean '{suggestion}'?"));
                    // The suggestion is actionable when the declaration is in
                    // this file: the note points at it.
                    match declaration_locations.get(&suggestion) {
                        Some(declaration) => {
                            diagnostic.with_note(crate::diagnostic::DiagnosticNote::new(
                                format!("'{suggestion}' is declared here"),
                                *declaration,
                            ))
                        }
                        None => diagnostic,
                    }
                }
                None => diagnostic,
            }
        }
        TypeResolveError::Arity {
            base,
            expected,
            found,
        } => Diagnostic::error(
            "NXL2001",
            format!("type '{base}' expects {expected} type argument(s), found {found}"),
            span,
        ),
    }
}

/// Rewrite bare type names in an annotation to the qualified names of the
/// declaring file, leaving declared type parameters untouched. The result is
/// self-contained: call-site instantiation can substitute type arguments and
/// resolve it without the caller's (different) alias table.
pub(crate) fn canonicalize_type_annotation(
    annotation: &str,
    aliases: &HashMap<String, String>,
    parameters: &[String],
) -> String {
    canonicalize_type_annotation_in(annotation, aliases, &HashMap::new(), parameters)
}

/// Canonical form of one type annotation in the declaring file's namespace.
///
/// Bare names resolve through `aliases` (own and selected-import types), and
/// qualified paths resolve through `module_aliases` (`m` for
/// `import app.math as m`) while dotted and `::` spellings normalize to one
/// `app::math::Name` identity. Whole identifier chains are rewritten at once,
/// so an already-qualified name is never rewritten segment by segment, and
/// quoted literals are copied verbatim.
pub(crate) fn canonicalize_type_annotation_in(
    annotation: &str,
    aliases: &HashMap<String, String>,
    module_aliases: &HashMap<String, String>,
    parameters: &[String],
) -> String {
    let mut canonical = String::with_capacity(annotation.len());
    let mut index = 0usize;
    while index < annotation.len() {
        let character = annotation[index..].chars().next().expect("in bounds");
        // Never rewrite the contents of a quoted literal, even if a malformed
        // annotation puts one in type position.
        if character == '"' || character == '\'' {
            let quote = character;
            canonical.push(quote);
            index += quote.len_utf8();
            while index < annotation.len() {
                let inner = annotation[index..].chars().next().expect("in bounds");
                index += inner.len_utf8();
                canonical.push(inner);
                if inner == '\\' {
                    if index < annotation.len() {
                        let escaped = annotation[index..].chars().next().expect("in bounds");
                        index += escaped.len_utf8();
                        canonical.push(escaped);
                    }
                    continue;
                }
                if inner == quote {
                    break;
                }
            }
            continue;
        }
        if !is_identifier_start(character) {
            canonical.push(character);
            index += character.len_utf8();
            continue;
        }
        let start = index;
        index += character.len_utf8();
        while index < annotation.len() {
            let ch = annotation[index..].chars().next().expect("in bounds");
            if !is_identifier_continue(ch) {
                break;
            }
            index += ch.len_utf8();
        }
        let mut parts = vec![annotation[start..index].to_owned()];
        loop {
            let mut look = index;
            if annotation[look..].starts_with("::") {
                look += 2;
            } else if annotation[look..].starts_with('.') {
                look += 1;
            } else {
                break;
            }
            let Some(ch) = annotation[look..].chars().next() else {
                break;
            };
            if !is_identifier_start(ch) {
                break;
            }
            let segment_start = look;
            look += ch.len_utf8();
            while look < annotation.len() {
                let c = annotation[look..].chars().next().expect("in bounds");
                if !is_identifier_continue(c) {
                    break;
                }
                look += c.len_utf8();
            }
            parts.push(annotation[segment_start..look].to_owned());
            index = look;
        }
        canonical.push_str(&canonicalize_type_path(
            &parts,
            aliases,
            module_aliases,
            parameters,
        ));
    }
    canonical
}

fn is_identifier_start(character: char) -> bool {
    character.is_ascii_alphabetic() || character == '_'
}

fn is_identifier_continue(character: char) -> bool {
    character.is_ascii_alphanumeric() || character == '_'
}

fn canonicalize_type_path(
    parts: &[String],
    aliases: &HashMap<String, String>,
    module_aliases: &HashMap<String, String>,
    parameters: &[String],
) -> String {
    if parts.len() == 1 {
        let identifier = &parts[0];
        if parameters.iter().any(|parameter| parameter == identifier) {
            return identifier.clone();
        }
        return aliases
            .get(identifier)
            .cloned()
            .unwrap_or_else(|| identifier.clone());
    }
    // A type alias may expand the first segment only when the rest names a
    // nested item (`Alias.Inner`); module aliases are matched by longest
    // prefix so `m.Box` and `app.math.Box` converge.
    for length in (1..parts.len()).rev() {
        let prefix = parts[..length].join("::");
        if let Some(module) = module_aliases.get(&prefix) {
            let mut out = module.clone();
            for part in &parts[length..] {
                out.push_str("::");
                out.push_str(part);
            }
            return out;
        }
    }
    let normalized = parts.join("::");
    if let Some(module) = module_aliases.get(&normalized) {
        return module.clone();
    }
    if !parameters.iter().any(|parameter| parameter == &parts[0]) {
        if let Some(base) = aliases.get(&parts[0]) {
            let mut out = base.clone();
            for part in &parts[1..] {
                out.push_str("::");
                out.push_str(part);
            }
            return out;
        }
    }
    normalized
}

/// Every `TypeAlias` declaration in a program, keyed by its (already
/// qualified) declared name, with its parameter list and target annotation.
pub(crate) fn type_alias_targets(program: &Program) -> HashMap<String, (Vec<String>, String)> {
    fn walk(statements: &[Statement], out: &mut HashMap<String, (Vec<String>, String)>) {
        for statement in statements {
            match statement {
                Statement::TypeAlias(alias) => {
                    out.insert(
                        alias.name.clone(),
                        (alias.type_parameters.clone(), alias.target.clone()),
                    );
                }
                Statement::Export(inner) => walk(std::slice::from_ref(inner), out),
                _ => {}
            }
        }
    }
    let mut out = HashMap::new();
    walk(&program.statements, &mut out);
    out
}

fn substitute_identifier_tokens(annotation: &str, bindings: &HashMap<String, String>) -> String {
    let mut result = String::with_capacity(annotation.len());
    let mut identifier = String::new();
    let flush = |identifier: &mut String, result: &mut String| {
        if identifier.is_empty() {
            return;
        }
        match bindings.get(identifier.as_str()) {
            Some(replacement) => result.push_str(replacement),
            None => result.push_str(identifier),
        }
        identifier.clear();
    };
    for character in annotation.chars() {
        if character.is_ascii_alphanumeric() || character == '_' {
            identifier.push(character);
        } else {
            flush(&mut identifier, &mut result);
            result.push(character);
        }
    }
    flush(&mut identifier, &mut result);
    result
}

/// Expand type aliases depth-first, bounded by `depth` so a recursive
/// alias cycle (`type A = B; type B = A`) stops instead of looping forever.
/// Type parameters of the enclosing generic signature are never rewritten.
pub(crate) fn expand_type_aliases(
    annotation: &str,
    aliases: &HashMap<String, (Vec<String>, String)>,
    params: &[String],
    depth: usize,
) -> String {
    if depth > 16 {
        return annotation.trim().to_owned();
    }
    let trimmed = annotation.trim();
    if let Some(inner) = trimmed.strip_prefix('&') {
        let (mutable, target) = inner
            .strip_prefix("mut ")
            .map_or((false, inner), |target| (true, target));
        let expanded = expand_type_aliases(target, aliases, params, depth + 1);
        return if mutable {
            format!("&mut {expanded}")
        } else {
            format!("&{expanded}")
        };
    }
    if trimmed.starts_with('[') && trimmed.ends_with(']') {
        let inner = &trimmed[1..trimmed.len() - 1];
        let expanded = expand_type_aliases(inner, aliases, params, depth + 1);
        return format!("Array<{expanded}>");
    }
    if trimmed.starts_with('(') && trimmed.ends_with(')') {
        let expanded = split_type_arguments(&trimmed[1..trimmed.len() - 1])
            .into_iter()
            .map(|argument| expand_type_aliases(argument, aliases, params, depth + 1))
            .collect::<Vec<_>>()
            .join(", ");
        return format!("({expanded})");
    }
    if let Some(open) = trimmed.find('<') {
        if !trimmed.ends_with('>') {
            return trimmed.to_owned();
        }
        let base = trimmed[..open].trim();
        let expanded_args = split_type_arguments(&trimmed[open + 1..trimmed.len() - 1])
            .into_iter()
            .map(|argument| expand_type_aliases(argument, aliases, params, depth + 1))
            .collect::<Vec<_>>();
        if let Some((alias_params, target)) = aliases.get(base) {
            if alias_params.len() == expanded_args.len() {
                let bindings = alias_params
                    .iter()
                    .cloned()
                    .zip(expanded_args)
                    .collect::<HashMap<_, _>>();
                let substituted = substitute_identifier_tokens(target, &bindings);
                return expand_type_aliases(&substituted, aliases, params, depth + 1);
            }
            // Arity mismatch: keep the written form so the normal diagnostic
            // path reports the mismatch.
            return format!("{base}<{}>", expanded_args.join(", "));
        }
        return format!("{base}<{}>", expanded_args.join(", "));
    }
    if params.iter().any(|parameter| parameter == trimmed) {
        return trimmed.to_owned();
    }
    match aliases.get(trimmed) {
        Some((alias_params, target)) if alias_params.is_empty() => {
            expand_type_aliases(target, aliases, params, depth + 1)
        }
        _ => trimmed.to_owned(),
    }
}

struct TypeResolutionEnv<'a> {
    known_types: &'a [String],
    aliases: &'a HashMap<String, String>,
    module_aliases: &'a HashMap<String, String>,
    generic_arities: &'a HashMap<String, usize>,
    params: &'a [String],
    declared_aliases: &'a HashMap<String, (Vec<String>, String)>,
    project_declared_types: &'a HashSet<String>,
}

fn resolve_type(name: &str, env: &TypeResolutionEnv<'_>) -> Result<Type, TypeResolveError> {
    let known_types = env.known_types;
    let aliases = env.aliases;
    let module_aliases = env.module_aliases;
    let generic_arities = env.generic_arities;
    let params = env.params;
    let declared_aliases = env.declared_aliases;
    let project_declared_types = env.project_declared_types;
    let canonicalized = canonicalize_type_annotation_in(name, aliases, module_aliases, params);
    let expanded = expand_type_aliases(&canonicalized, declared_aliases, params, 0);
    let name = expanded.as_str();
    // A name is a type only when a file in this project actually declares it.
    // Selected imports also alias functions, so membership of the alias table
    // alone must never turn a function name into a phantom nominal type.
    let is_declared = |base: &str| {
        known_types.iter().any(|known| known == base)
            || project_declared_types.contains(base)
            || aliases
                .get(base)
                .is_some_and(|qualified| project_declared_types.contains(qualified))
    };
    // A function's own type parameters are in scope before any concrete type.
    if params.iter().any(|param| param == name) {
        return Ok(Type::Param(param_identity(name)));
    }
    // A reference annotation (`&T`, `&mut T`) validates the type it wraps:
    // strip the wrapper before looking for a generic instantiation, so
    // `&Box<Int>` and `&[Int]` are not mistaken for types named `&Box`/`&[`.
    let checked = name
        .strip_prefix('&')
        .map(|rest| rest.strip_prefix("mut ").unwrap_or(rest))
        .unwrap_or(name)
        .trim();
    // Validate explicit instantiation of locally declared generic types.
    if let Some(open) = checked.find('<') {
        if checked.ends_with('>') {
            let base = &checked[..open];
            // A declared type shadows the builtin spelling, so the container
            // names are not reserved globally (WP-B).
            let declared_here = generic_arities.contains_key(base) || is_declared(base);
            let is_builtin = !declared_here
                && matches!(
                    base,
                    "Array"
                        | "List"
                        | "Option"
                        | "Optional"
                        | "Task"
                        | "Channel"
                        | "Result"
                        | "Map"
                );
            if !is_builtin {
                let arguments = split_type_arguments(&checked[open + 1..checked.len() - 1]);
                match generic_arities.get(base) {
                    Some(&expected) if expected != arguments.len() => {
                        return Err(TypeResolveError::Arity {
                            base: base.to_owned(),
                            expected,
                            found: arguments.len(),
                        });
                    }
                    Some(_) => {}
                    None => {
                        // Imported generic types are declared in another file;
                        // their arity is validated where they are declared.
                        if !is_declared(base) {
                            return Err(TypeResolveError::Unknown);
                        }
                    }
                }
            }
        }
    }
    crate::nir::type_from_name_scoped(name, aliases, params, &is_declared)
        .or_else(|| {
            // A declared nominal type, written in canonical form or imported
            // under a bare name whose target this project declares.
            is_declared(name).then(|| Type::Generic(nominal_identity(name)))
        })
        .ok_or(TypeResolveError::Unknown)
}
