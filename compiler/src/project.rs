//! Phase 4 — multi-file NXL projects.
//!
//! Maps dotted module paths to files, loads transitive imports in dependency
//! order, and renames top-level items so independently authored files share
//! one lowering unit without collisions.
//!
//! Conventions (documented in `docs/04-language-reference.md`):
//! - `importPath` segments map to directories under the entry file's parent:
//!   `app.math` next to `src/main.nxl` lives in `src/app/math.nxl`.
//! - Only the named module file loads; there are no package init files.
//! - The entry file keeps the root namespace (`""`); every other module
//!   `p` owns `p::Name` for its top-level functions and types (`#` stays
//!   reserved for methods: `Type#method`). Top-level `let` bindings stay
//!   shared (a collision is NXL2005, like one file).
//! - Missing module files are tolerated: the import binds nothing and the
//!   use site fails with NXL2002, exactly like single-file mode.
//! - `module` declarations are informational only in this phase.

use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};

use crate::ast::{Program, Statement};
use crate::diagnostic::Diagnostic;
use crate::source::{SourceFile, Span};

/// One loaded source file: `path` is dotted (`""` for the entry file).
#[derive(Clone, Debug)]
pub struct ProjectModule {
    pub path: String,
    pub program: Program,
    pub source_name: String,
}

/// A parsed import statement, resolved against the importing file.
#[derive(Clone, Debug, PartialEq)]
pub enum ModuleImport {
    /// `import a.b` / `import a.b as c`: namespace access as `c.*`.
    Whole { path: String, alias: String },
    /// `from a.b import x, y`: direct access to `x`, `y`.
    Selected { path: String, names: Vec<String> },
}

/// Parse the import statements of one program.
pub fn parse_imports(program: &Program) -> Vec<ModuleImport> {
    let mut out = Vec::new();
    for statement in &program.statements {
        if let Statement::Import {
            path,
            alias,
            selected,
            ..
        } = statement
        {
            let dotted = path.join(".");
            if selected.is_empty() {
                out.push(ModuleImport::Whole {
                    alias: alias
                        .clone()
                        .unwrap_or_else(|| path.last().cloned().unwrap_or_default()),
                    path: dotted,
                });
            } else {
                out.push(ModuleImport::Selected {
                    path: dotted,
                    names: selected.clone(),
                });
            }
        }
    }
    out
}

/// Dotted path to a file under `base_dir`: `app.math` -> `base/app/math.nxl`.
pub fn module_file(base_dir: &Path, dotted: &str) -> PathBuf {
    let mut path = base_dir.to_owned();
    for segment in dotted.split('.') {
        path.push(segment);
    }
    path.set_extension("nxl");
    path
}

/// Load the entry file plus every transitively imported module that exists on
/// disk, in dependency order (dependencies before dependents). `entry_path`
/// is dotted (`""` for a bare file); `entry_text` is its content.
///
/// A file that does not parse is recorded and skipped, so the other files of
/// the project are still loaded and their own parse errors are reported too:
/// parse errors in different files are independent. The caller gets the first
/// error; [`load_project_collecting`] returns all of them.
pub fn load_project(
    base_dir: &Path,
    entry_path: &str,
    entry_text: &str,
    entry_name: &str,
) -> crate::diagnostic::DiagnosticResult<Vec<ProjectModule>> {
    let (modules, diagnostics) =
        load_project_collecting(base_dir, entry_path, entry_text, entry_name)?;
    match diagnostics.into_iter().next() {
        Some(diagnostic) => Err(Box::new(diagnostic)),
        None => Ok(modules),
    }
}

struct LoadState<'a> {
    modules: &'a mut Vec<ProjectModule>,
    loaded: &'a mut HashSet<String>,
    in_stack: &'a mut Vec<String>,
    diagnostics: &'a mut Vec<Diagnostic>,
}

/// Load the project and return every parse diagnostic it produced, not only
/// the first one.
pub fn load_project_collecting(
    base_dir: &Path,
    entry_path: &str,
    entry_text: &str,
    entry_name: &str,
) -> crate::diagnostic::DiagnosticResult<(Vec<ProjectModule>, Vec<Diagnostic>)> {
    let mut modules = Vec::new();
    let mut loaded: HashSet<String> = HashSet::new();
    let mut in_stack: Vec<String> = Vec::new();
    let mut diagnostics = Vec::new();
    load_module(
        base_dir,
        entry_path,
        entry_text,
        entry_name,
        &mut LoadState {
            modules: &mut modules,
            loaded: &mut loaded,
            in_stack: &mut in_stack,
            diagnostics: &mut diagnostics,
        },
    )?;
    Ok((modules, diagnostics))
}

fn load_module(
    base_dir: &Path,
    dotted: &str,
    text: &str,
    source_name: &str,
    state: &mut LoadState<'_>,
) -> crate::diagnostic::DiagnosticResult<()> {
    if state.loaded.contains(dotted) {
        return Ok(());
    }
    if state.in_stack.iter().any(|entry| entry == dotted) {
        let mut chain = state.in_stack.clone();
        chain.push(dotted.to_owned());
        return Err(Diagnostic::error(
            "NXL2002",
            format!("circular import detected: {}", chain.join(" -> ")),
            Span::default(),
        ));
    }
    state.in_stack.push(dotted.to_owned());
    let source = SourceFile::new(source_name, text);
    // A parse error belongs to the file it was raised in: recording the file
    // here is what lets the diagnostic point at the right place. A file that
    // does not parse is recorded and skipped, so the other files of the
    // project still report their own errors.
    let program = match crate::parse_source(&source) {
        Ok(program) => program,
        Err(diagnostic) => {
            state
                .diagnostics
                .push(*diagnostic.with_file(source_name.to_owned()));
            state.in_stack.pop();
            state.loaded.insert(dotted.to_owned());
            return Ok(());
        }
    };
    for import in parse_imports(&program) {
        let path = match &import {
            ModuleImport::Whole { path, .. } | ModuleImport::Selected { path, .. } => path.clone(),
        };
        if state.loaded.contains(&path) {
            continue;
        }
        let file = module_file(base_dir, &path);
        // Missing files are tolerated (use sites fail with NXL2002).
        if let Ok(text) = std::fs::read_to_string(&file) {
            let name = file.to_string_lossy().into_owned();
            load_module(base_dir, &path, &text, &name, state)?;
        }
    }
    state.in_stack.pop();
    state.loaded.insert(dotted.to_owned());
    state.modules.push(ProjectModule {
        path: dotted.to_owned(),
        program,
        source_name: source_name.to_owned(),
    });
    Ok(())
}

/// Normalise a dotted module path for qualified names
/// (`app.math` becomes `app::math`).
pub fn normalize_path(dotted: &str) -> String {
    dotted.replace('.', "::")
}

/// Qualify a top-level item name: entry items stay bare, others get
/// `p::Name` (`app.math` + `add` becomes `app::math::add`).
/// (`#` is reserved for method mangling.)
pub fn qualify(module: &str, name: &str) -> String {
    if module.is_empty() {
        name.to_owned()
    } else {
        format!("{}::{name}", normalize_path(module))
    }
}

/// Rename top-level functions and type declarations of non-entry modules so
/// independently authored files cannot collide after merging.
pub fn qualify_module_items(module: &mut ProjectModule) {
    // Entry items keep their bare names (`qualify("", name)` is a no-op), but
    // the entry file's field and `impl` annotations are canonicalized exactly
    // like every other file, so an entry implementation for an imported type
    // names the qualified target.
    fn rename(statement: &mut Statement, prefix: &str) {
        match statement {
            Statement::Function(function) => {
                if let Some(name) = function.name.clone() {
                    function.name = Some(qualify(prefix, &name));
                }
            }
            Statement::TypeDeclaration(declaration) => {
                declaration.name = qualify(prefix, &declaration.name.clone());
            }
            Statement::TypeAlias(alias) => {
                alias.name = qualify(prefix, &alias.name.clone());
            }
            Statement::Export(inner) => rename(inner, prefix),
            _ => {}
        }
    }
    let path = module.path.clone();
    for statement in &mut module.program.statements {
        rename(statement, &path);
    }
    // Field and variant annotations belong to the declaring file's namespace.
    // Qualify them now so construction sites in other files can resolve the
    // declared types without importing every name themselves.
    let imports = parse_imports(&module.program);
    let aliases = file_aliases(&module.path, &module.program, &imports);
    let module_aliases = file_module_aliases(&module.path, &imports);
    fn canonicalize_fields(
        statement: &mut Statement,
        aliases: &HashMap<String, String>,
        module_aliases: &HashMap<String, String>,
    ) {
        match statement {
            Statement::TypeDeclaration(declaration) => {
                for field in &mut declaration.fields {
                    field.annotation = crate::hir::canonicalize_type_annotation_in(
                        &field.annotation,
                        aliases,
                        module_aliases,
                        &declaration.type_parameters,
                    );
                }
                for variant in &mut declaration.variants {
                    for payload in &mut variant.payload {
                        *payload = crate::hir::canonicalize_type_annotation_in(
                            payload,
                            aliases,
                            module_aliases,
                            &declaration.type_parameters,
                        );
                    }
                }
            }
            // `impl` targets and trait names belong to the declaring file too,
            // so an implementation in a non-entry module names the qualified
            // type/trait that the merged program declares.
            Statement::ImplBlock(implementation) => {
                implementation.target = crate::hir::canonicalize_type_annotation_in(
                    &implementation.target,
                    aliases,
                    module_aliases,
                    &[],
                );
                if let Some(trait_name) = &mut implementation.trait_name {
                    *trait_name = crate::hir::canonicalize_type_annotation_in(
                        trait_name,
                        aliases,
                        module_aliases,
                        &[],
                    );
                }
            }
            // Alias targets belong to the declaring file as well, so an alias
            // imported into another module expands to canonical names.
            Statement::TypeAlias(alias) => {
                alias.target = crate::hir::canonicalize_type_annotation_in(
                    &alias.target,
                    aliases,
                    module_aliases,
                    &alias.type_parameters,
                );
            }
            Statement::Export(inner) => canonicalize_fields(inner, aliases, module_aliases),
            _ => {}
        }
    }
    for statement in &mut module.program.statements {
        canonicalize_fields(statement, &aliases, &module_aliases);
    }
}

/// Bare top-level declaration names of one module (functions, types, aliases).
fn top_level_names(path: &str, program: &Program) -> HashSet<String> {
    let prefix = if path.is_empty() {
        String::new()
    } else {
        format!("{}::", normalize_path(path))
    };
    fn strip(name: &str, prefix: &str) -> String {
        if prefix.is_empty() {
            name.to_owned()
        } else {
            name.strip_prefix(prefix).unwrap_or(name).to_owned()
        }
    }
    fn walk(statements: &[Statement], prefix: &str, out: &mut HashSet<String>) {
        for statement in statements {
            match statement {
                Statement::Function(function) => {
                    if let Some(name) = &function.name {
                        out.insert(strip(name, prefix));
                    }
                }
                Statement::TypeDeclaration(declaration) => {
                    out.insert(strip(&declaration.name, prefix));
                }
                Statement::TypeAlias(alias) => {
                    out.insert(strip(&alias.name, prefix));
                }
                Statement::Export(inner) => walk(std::slice::from_ref(inner), prefix, out),
                _ => {}
            }
        }
    }
    let mut out = HashSet::new();
    walk(&program.statements, &prefix, &mut out);
    out
}

/// Whether a dotted import path names a stdlib module rather than a project
/// file. Stdlib names are never on disk, so selected-name validation skips
/// them.
pub(crate) fn is_stdlib_module(dotted: &str) -> bool {
    crate::stdlib::canonical_module(&normalize_path(dotted)).is_some()
}

/// A module's `module` declaration must name the module's own path.
fn validate_module_declaration(module: &ProjectModule) -> crate::diagnostic::DiagnosticResult<()> {
    for statement in &module.program.statements {
        if let Statement::Module { path, span } = statement {
            let written = path.join(".");
            if module.path.is_empty() {
                return Err(Diagnostic::error(
                    "NXL2002",
                    format!("the entry file cannot declare module '{written}'"),
                    *span,
                )
                .with_help("remove the module declaration; the entry file is the root namespace"));
            }
            if written != module.path {
                let expected_file = format!("{}.nxl", module.path.replace('.', "/"));
                return Err(Diagnostic::error(
                    "NXL2002",
                    format!(
                        "module declaration '{written}' does not match the file's module path '{}'",
                        module.path
                    ),
                    *span,
                )
                .with_help(format!(
                    "declare `module {};` or move the file to {}",
                    module.path, expected_file
                )));
            }
        }
    }
    Ok(())
}

/// Validate the name-resolution rules that A2 makes explicit: no ambiguous
/// selected imports, no duplicate module aliases, no imported name silently
/// shadowing a declaration in the importing file, no selecting a name that the
/// imported module does not declare, and `module` declarations matching their
/// file path.
fn validate_module_names(modules: &[ProjectModule]) -> crate::diagnostic::DiagnosticResult<()> {
    let declared = modules
        .iter()
        .map(|module| {
            (
                module.path.clone(),
                top_level_names(&module.path, &module.program),
            )
        })
        .collect::<HashMap<_, _>>();
    let loaded = declared.keys().cloned().collect::<HashSet<_>>();
    let mut variants_by_module: HashMap<String, HashSet<String>> = HashMap::new();
    for module in modules {
        validate_module_declaration(module)?;
        let local = declared.get(&module.path).cloned().unwrap_or_default();
        // Enum variant names are imported as values (`from app.words import Hi`)
        // and are therefore valid selected-import targets.
        let mut variant_names: HashSet<String> = HashSet::new();
        for statement in &module.program.statements {
            if let Statement::TypeDeclaration(declaration) = statement {
                if matches!(declaration.kind, crate::ast::DeclarationKind::Enum) {
                    for variant in &declaration.variants {
                        variant_names.insert(variant.name.clone());
                    }
                }
            }
        }
        variants_by_module.insert(module.path.clone(), variant_names);
        let mut alias_sources: HashMap<String, String> = HashMap::new();
        let mut selected_sources: HashMap<String, String> = HashMap::new();
        for statement in &module.program.statements {
            let Statement::Import {
                path,
                alias,
                selected,
                span,
            } = statement
            else {
                continue;
            };
            let dotted = path.join(".");
            if selected.is_empty() {
                let alias = alias
                    .clone()
                    .unwrap_or_else(|| path.last().cloned().unwrap_or_default());
                if let Some(existing) = alias_sources.get(&alias) {
                    if *existing != dotted {
                        return Err(Diagnostic::error(
                            "NXL2002",
                            format!(
                                "module alias '{alias}' is imported from both '{existing}' and '{dotted}'"
                            ),
                            *span,
                        )
                        .with_help("give each import a distinct alias with `as`"));
                    }
                } else {
                    alias_sources.insert(alias, dotted);
                }
                continue;
            }
            for name in selected {
                if let Some(existing) = selected_sources.get(name) {
                    if *existing != dotted {
                        return Err(Diagnostic::error(
                            "NXL2002",
                            format!(
                                "imported name '{name}' is ambiguous: declared in both '{existing}' and '{dotted}'"
                            ),
                            *span,
                        )
                        .with_help(format!(
                            "import '{name}' from only one module, or access it through a module alias"
                        )));
                    }
                } else {
                    selected_sources.insert(name.clone(), dotted.clone());
                }
                if local.contains(name) {
                    return Err(Diagnostic::error(
                        "NXL2002",
                        format!("imported name '{name}' collides with a declaration in this file"),
                        *span,
                    )
                    .with_help(format!(
                        "rename the declaration, or access '{dotted}' through a module alias"
                    )));
                }
                // A tolerated missing module is not validated here: the use
                // site reports it with the module's expected path.
                if !loaded.contains(&dotted) || is_stdlib_module(&dotted) {
                    continue;
                }
                let available = declared.get(&dotted).cloned().unwrap_or_default();
                let module_variants = variants_by_module.get(&dotted).cloned().unwrap_or_default();
                if !available.contains(name) && !module_variants.contains(name) {
                    let mut diagnostic = Diagnostic::error(
                        "NXL2002",
                        format!("module '{dotted}' has no top-level declaration named '{name}'"),
                        *span,
                    );
                    diagnostic = match crate::diagnostic::closest_name(
                        name,
                        available.iter().map(String::as_str),
                    ) {
                        Some(suggestion) => {
                            diagnostic.with_help(format!("did you mean '{suggestion}'?"))
                        }
                        None => {
                            let mut names = available.into_iter().collect::<Vec<_>>();
                            names.sort();
                            diagnostic.with_help(format!(
                                "module '{dotted}' declares: {}",
                                names.join(", ")
                            ))
                        }
                    };
                    return Err(diagnostic);
                }
            }
        }
    }
    Ok(())
}

/// Compile an already-loaded module set to NIR.
pub fn compile_modules(
    modules: &mut [ProjectModule],
) -> crate::diagnostic::DiagnosticResult<crate::nir::Module> {
    for module in modules.iter_mut() {
        qualify_module_items(module);
    }
    validate_module_names(modules)?;
    // Project-wide name facts, so one file's resolution sees every module's
    // declarations and aliases instead of only the names it imported.
    let mut declared_types = HashSet::new();
    let mut alias_targets = HashMap::new();
    let loaded_modules: HashSet<String> =
        modules.iter().map(|module| module.path.clone()).collect();
    let mut missing_modules = HashSet::new();
    for module in modules.iter() {
        declared_types.extend(crate::hir::declared_type_names(&module.program));
        let imports = parse_imports(&module.program);
        alias_targets.extend(file_alias_targets(&module.path, &module.program, &imports));
        for import in &imports {
            let path = match import {
                crate::project::ModuleImport::Whole { path, .. }
                | crate::project::ModuleImport::Selected { path, .. } => path.clone(),
            };
            if !loaded_modules.contains(&path) && !is_stdlib_module(&path) {
                missing_modules.insert(path);
            }
        }
    }
    let mut files = Vec::with_capacity(modules.len());
    for module in modules {
        let context = module_context(module, &declared_types, &alias_targets, &missing_modules);
        // A diagnostic raised while analysing this file belongs to this file.
        let hir = crate::hir::analyze_module(&module.program, module.source_name.clone(), &context)
            .map_err(|diagnostic| diagnostic.with_file(module.source_name.clone()))?;
        let imports = parse_imports(&module.program);
        let aliases = file_aliases(&module.path, &module.program, &imports);
        let module_aliases = file_module_aliases(&module.path, &imports);
        let file_alias_targets = file_alias_targets(&module.path, &module.program, &imports);
        files.push(crate::nir::ProjectFile {
            path: module.path.clone(),
            hir,
            imports,
            aliases,
            module_aliases,
            alias_targets: file_alias_targets,
        });
    }
    crate::nir::lower_project_files(&files)
}

/// Bare-to-qualified type aliases for one file: own-module types plus
/// selected imports (which may name types or functions; harmless either way).
pub(crate) fn file_aliases(
    path: &str,
    program: &Program,
    imports: &[ModuleImport],
) -> HashMap<String, String> {
    let mut aliases = HashMap::new();
    for statement in &program.statements {
        let name = match statement {
            Statement::TypeDeclaration(declaration) => Some(&declaration.name),
            Statement::TypeAlias(alias) => Some(&alias.name),
            Statement::Export(inner) => match &**inner {
                Statement::TypeDeclaration(declaration) => Some(&declaration.name),
                Statement::TypeAlias(alias) => Some(&alias.name),
                _ => None,
            },
            _ => None,
        };
        if let Some(qualified) = name {
            let bare = if path.is_empty() {
                qualified.clone()
            } else {
                let prefix = format!("{}::", normalize_path(path));
                qualified
                    .strip_prefix(&prefix)
                    .unwrap_or(qualified)
                    .to_owned()
            };
            aliases.insert(bare, qualified.clone());
        }
    }
    for import in imports {
        if let ModuleImport::Selected { path, names } = import {
            for name in names {
                aliases
                    .entry(name.clone())
                    .or_insert_with(|| qualify(path, name));
            }
        }
    }
    aliases
}

/// Module-alias and full-path rewrites for one file: `import app.math as m`
/// makes both `m` and `app.math` name the canonical `app::math`. The file's
/// own path is included so an already-qualified self-reference is stable.
pub(crate) fn file_module_aliases(path: &str, imports: &[ModuleImport]) -> HashMap<String, String> {
    let mut aliases = HashMap::new();
    if !path.is_empty() {
        let own = normalize_path(path);
        aliases.insert(own.clone(), own);
    }
    for import in imports {
        if let ModuleImport::Whole { path, alias } = import {
            let canonical = normalize_path(path);
            aliases.insert(alias.clone(), canonical.clone());
            aliases.insert(path.clone(), canonical);
        }
    }
    aliases
}

/// Type-alias targets of one file, keyed by the declared (canonical) alias
/// name and canonicalized into the declaring file's namespace. Keys are
/// canonical so an alias imported into another module still expands.
pub(crate) fn file_alias_targets(
    path: &str,
    program: &Program,
    imports: &[ModuleImport],
) -> HashMap<String, (Vec<String>, String)> {
    let aliases = file_aliases(path, program, imports);
    let module_aliases = file_module_aliases(path, imports);
    fn walk(
        statements: &[Statement],
        aliases: &HashMap<String, String>,
        module_aliases: &HashMap<String, String>,
        out: &mut HashMap<String, (Vec<String>, String)>,
    ) {
        for statement in statements {
            match statement {
                Statement::TypeAlias(alias) => {
                    out.insert(
                        alias.name.clone(),
                        (
                            alias.type_parameters.clone(),
                            crate::hir::canonicalize_type_annotation_in(
                                &alias.target,
                                aliases,
                                module_aliases,
                                &alias.type_parameters,
                            ),
                        ),
                    );
                }
                Statement::Export(inner) => {
                    walk(std::slice::from_ref(inner), aliases, module_aliases, out)
                }
                _ => {}
            }
        }
    }
    let mut out = HashMap::new();
    walk(&program.statements, &aliases, &module_aliases, &mut out);
    out
}

/// Name-resolution context for one file: own-module types plus selected
/// imports, the project-wide declared type names, and the project-wide alias
/// targets. Selected imports may name functions, so `declared_types` is what
/// keeps an imported function from becoming a phantom type.
fn module_context(
    module: &ProjectModule,
    declared_types: &HashSet<String>,
    alias_targets: &HashMap<String, (Vec<String>, String)>,
    missing_modules: &HashSet<String>,
) -> crate::hir::ModuleContext {
    let imports = parse_imports(&module.program);
    crate::hir::ModuleContext {
        module: module.path.clone(),
        aliases: file_aliases(&module.path, &module.program, &imports),
        module_aliases: file_module_aliases(&module.path, &imports),
        declared_types: declared_types.clone(),
        alias_targets: alias_targets.clone(),
        missing_modules: missing_modules.clone(),
    }
}

/// Read the entry file and compile the whole project to NIR.
/// `entry_file` is the entry source path; its parent directory is the
/// module base and its dotted path is always the root namespace.
pub fn compile_project(
    entry_file: &Path,
) -> crate::diagnostic::DiagnosticResult<crate::nir::Module> {
    let base = entry_file
        .parent()
        .map(Path::to_path_buf)
        .unwrap_or_else(|| PathBuf::from("."));
    compile_project_with_modules(entry_file, &base)
}

/// Compile a project file whose module root is not its own directory.
///
/// A test in `tests/` importing `app.config` means `src/app/config.nxl`: the
/// modules belong to the project, not to the file that happens to import them.
/// Deriving the root from the importing file would look in `tests/app/`, so
/// the caller passes the entry's directory instead.
pub fn compile_project_with_modules(
    entry_file: &Path,
    module_root: &Path,
) -> crate::diagnostic::DiagnosticResult<crate::nir::Module> {
    let (module, diagnostics) = compile_project_collecting(entry_file, module_root)?;
    match diagnostics.into_iter().next() {
        Some(diagnostic) => Err(Box::new(diagnostic)),
        None => Ok(module.expect("a project without diagnostics has a module")),
    }
}

/// Compile the project and return every diagnostic it produced, with the
/// lowered module when there is none.
///
/// Parse errors in different files are independent, so they are reported
/// together; a semantic error is reported on its own, because the rest of the
/// project cannot be checked reliably once one file fails to lower.
pub fn compile_project_collecting(
    entry_file: &Path,
    module_root: &Path,
) -> crate::diagnostic::DiagnosticResult<(Option<crate::nir::Module>, Vec<Diagnostic>)> {
    let text = std::fs::read_to_string(entry_file).map_err(|e| {
        Diagnostic::error(
            "NXL12006",
            format!("cannot read '{}': {e}", entry_file.to_string_lossy()),
            Span::default(),
        )
    })?;
    let entry_name = entry_file.to_string_lossy().into_owned();
    let (mut modules, diagnostics) = load_project_collecting(module_root, "", &text, &entry_name)?;
    if !diagnostics.is_empty() {
        return Ok((None, diagnostics));
    }
    let module = compile_modules(&mut modules)?;
    Ok((Some(module), Vec::new()))
}

/// Map every loaded module path to its source for diagnostics and tests.
pub fn module_index(modules: &[ProjectModule]) -> HashMap<String, String> {
    modules
        .iter()
        .map(|module| (module.path.clone(), module.source_name.clone()))
        .collect()
}
