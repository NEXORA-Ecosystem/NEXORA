use crate::ast::{Program, Statement};
use crate::diagnostic::Diagnostic;
use crate::nir::{
    nominal_identity, param_identity, split_type_arguments, FunctionSignature, Type,
};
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
}

pub fn analyze(program: &Program, source_name: impl Into<String>) -> Result<HirModule, Diagnostic> {
    analyze_module(program, source_name, &ModuleContext::default())
}

pub fn analyze_module(
    program: &Program,
    source_name: impl Into<String>,
    context: &ModuleContext,
) -> Result<HirModule, Diagnostic> {
    let type_names = program
        .statements
        .iter()
        .filter_map(declared_type_name)
        .collect::<Vec<_>>();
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
                    &type_names,
                    &context.aliases,
                    &context.module_aliases,
                    &generic_arities,
                    &type_parameters,
                )
                .map_err(|error| type_diagnostic(error, annotation, parameter.span))?,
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
                &type_names,
                &context.aliases,
                &context.module_aliases,
                &generic_arities,
                &type_parameters,
            )
            .map_err(|error| type_diagnostic(error, annotation, function.span))?,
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

fn type_diagnostic(
    error: TypeResolveError,
    annotation: &str,
    span: crate::source::Span,
) -> Diagnostic {
    match error {
        TypeResolveError::Unknown => {
            Diagnostic::error("NXL2004", format!("unknown type '{annotation}'"), span)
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

fn resolve_type(
    name: &str,
    known_types: &[String],
    aliases: &HashMap<String, String>,
    module_aliases: &HashMap<String, String>,
    generic_arities: &HashMap<String, usize>,
    params: &[String],
) -> Result<Type, TypeResolveError> {
    let canonicalized = canonicalize_type_annotation_in(name, aliases, module_aliases, params);
    let name = canonicalized.as_str();
    let is_declared = |base: &str| {
        known_types.iter().any(|known| known == base)
            || aliases.contains_key(base)
            || aliases.values().any(|qualified| qualified == base)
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
            aliases
                .get(name)
                .map(|qualified| Type::Generic(nominal_identity(qualified)))
        })
        .or_else(|| {
            aliases
                .values()
                .any(|qualified| qualified == name)
                .then(|| Type::Generic(nominal_identity(name)))
        })
        .or_else(|| {
            known_types
                .iter()
                .any(|known| known == name)
                .then(|| Type::Generic(nominal_identity(name)))
        })
        .ok_or(TypeResolveError::Unknown)
}
