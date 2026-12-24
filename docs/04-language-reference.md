# Language Reference (implemented subset)

> **Status (Programme C2 Phase 1 reconciliation).** This document describes the
> *implemented subset* only. The design-level specification is
> [specifications/language-specification.md](../specifications/language-specification.md);
> a design in that document is not a claim of implementation. The authoritative
> evidence of what is implemented is the conformance matrix
> ([specifications/language-conformance.md](../specifications/language-conformance.md))
> with its machine-checked IDs, plus per-backend declarations in
> [specifications/backend-capability-matrix.md](../specifications/backend-capability-matrix.md).
> Where this document and the matrix disagree, the matrix (locked by tests) wins.

The canonical grammar is [specifications/nxl-grammar.ebnf](../specifications/nxl-grammar.ebnf). The parser in `compiler/src/parser.rs` accepts the following forms (tested by `compiler/tests/language_frontend_tests.rs`):

- variables: `let x = 1;`, `let mut i = 0;`, `let name: Int = 42;` (`let` is immutable by default; `mut` makes it assignable)
- constants/mutability: `const` (lowered as an immutable binding, no compile-time evaluation), `mut`
- functions: `fn add(a: Int, b: Int) -> Int { return a + b; }`, async variants
- control flow: `if cond { } else { }`, `while cond { }`, `loop { }` with `break`/`continue`
- `for i in iter { }`, `match v { ... }`, `try { } catch { } finally { }`, `throw`
- types: `struct`, `class`, `actor`, `interface`, `trait`, `enum`, `impl`, type aliases
- generics on declarations, typed channels `channel`, closures in expressions
- modules: `module path;`, `import` with alias/selected, `export`
- concurrency: `async fn`, `await`, `spawn`
- strings with interpolation, single-quoted strings, numeric bases, raw strings, comments

Parsing is broader than lowering. Forms that parse but are not lowered are
listed per phase below; they report `NXL2007` rather than being silently
ignored. In particular, `?.`, set literals, tuple values/patterns, `null`,
and `yield` are syntax-only today. String-keyed map literals (`{ "k": v }`)
are implemented (lowered to `std.collections.empty_map`/`insert`; homogeneous
values, String keys only).

Every construct the parser accepts is classified in
[`specifications/language-conformance.md`](../specifications/language-conformance.md):
AST form, lowering, VM, backend and status (Implemented, Partially
implemented, Experimental, Parsed but not lowered, Unsupported, Not
implemented), with the evidence for each row. The classification is locked by
`compiler/tests/module_3_1_a5_tests.rs`, so the reference and the compiler
cannot drift apart.

Generic functions and generic structs are type-checked with explicit or inferred type arguments (Modules 2.2-2.7): `fn id<T>(x: T) -> T`, `struct Box<T> { value: T }`, `Box<Int> { value: 1 }`, and `id(borrow n)` bind `T` from the argument. `Option<T>` and `Optional<T>` are one canonical identity, including when nested, and a declared user type shadows a builtin container name (`struct Option<T>` is usable). Function-level `where T: Bound` constraints are validated against declared traits/interfaces and enforced at instantiation using `impl Bound for Type` blocks (`NXL2014` on violation); inline `<T: Bound>` bounds are rejected with a help pointing at `where`; constraints on type declarations are rejected. Semantics NOT yet supported: lifetime parameters, associated types, monomorphization, trait objects, and constructing an instance from the enclosing function's own type parameters (`fn pair<A, B>() -> Pair<A, B> { .. }` is rejected with NXL2014).

Generic methods are supported (Module 3.1, A3). An `impl` block may declare type parameters (`impl Box<T> { fn get() -> T { .. } }`), implement a trait for a generic type (`impl Greeter for Box<T> { .. }`), implement a trait for one instantiation (`impl Greeter for Box<Int> { .. }`), or instantiate the trait itself (`impl Repository<Int> for Repo { .. }`). The type list on an `impl` head is read as instantiation arguments when its names are types the program knows (`Box<Int>`) and as type parameters otherwise (`Box<T>`); a method inherits the type parameters its own annotations mention. A method call on a generic receiver is instantiated at the receiver's type arguments, so `box.get()` on a `Box<Int>` has the result type `Int` and the method's `where` bounds are checked against `Int` (`NXL2014` when unsatisfied); a method call cannot carry type arguments of its own (`NXL2014`), and a mismatching `impl` type-parameter count is `NXL2001`. The strategy is type erasure with signature instantiation — a generic body is lowered once and checked against erased parameters, and every call site substitutes its own type arguments; the compiler does not monomorphize. See `specifications/language-specification.md` §12 for the full type model.

A generic function may pass its own type parameter on to another generic
function (Module 3.1, A5): `fn outer<T>(v: T) -> T { return inner<T>(v); }`. The
callee is instantiated with the caller's (still erased) parameter, so the
`where` bound of the callee has to be declared by the enclosing function as
well (`NXL2014` names the missing bound). The inferred spelling (`inner(v)`)
cannot carry a type parameter and is refused with `NXL2014` and a help that
points at the explicit form.

Ownership and borrowing have lexical enforcement (Modules 2.4-2.7): explicit `move`, `borrow`/`ref` (`&T`), `borrow mut`/`ref mut` (`&mut T`), `*r` reads, `*r = v` writes, `(*r).field = v` / `(*r)[i] = v` place updates, conflict detection, use-after-move prevention, and escape rejection for returns, fields, enum payloads, closures, and `async` blocks. A reference argument is accepted only where the *declared* parameter type is a reference; passing one to an unannotated generic parameter, an unresolved dynamic call, or any other untrackable slot is `NXL2017`, including for indirect/closure calls. See `specifications/language-specification.md` §6. This is not a proof of memory safety: alias analysis through aggregates/FFI, lifetime parameters, and NLL remain future work.

Diagnostics (Module 3.1, A6) name the file they were raised in, with an
exact line and column: an error inside an imported module points at that
module, not at the entry file. The human-readable form starts with the stable
bare line and continues with the position and the source excerpt; a
"did you mean" suggestion carries a related location pointing at the
declaration it means. `nxlc check --json` prints the same information as
machine-readable JSON, with every key always present. Parse errors in
different files are independent and are reported together. The code
catalogue is in [`docs/26-diagnostics.md`](26-diagnostics.md).

Static type checking (Module 3.1, A4) rejects an invalid program before it runs, with the same rules for every module, backend and generic instantiation:

- assignment compatibility: `let x: T = v`, a later `x = v`, a field assignment (`s.f = v`, at any depth), and an element assignment (`values[0] = v`) each require the value to fit the declared type (`NXL2001`); a generic value keeps its instantiation, so `Box<Int>` and `Box<String>` are not interchangeable
- call arguments: the argument count must match the declared parameter count (`NXL2009`) and each argument must fit its parameter type (`NXL2001`), for functions, methods, class methods, spawned methods and calls through a closure value; a generic callee is substituted first, so the argument is checked against the instantiation
- return types: a returned value must fit the declared return type (`NXL2001`), a value-returning function must return on every path, and a method call or a call through a closure keeps the declared result type of its target
- references: a reference argument needs a reference parameter (`NXL2017`), and a `&mut T` parameter needs a mutable borrow (`NXL2015`); a `&mut T` fits a `&T` parameter
- the dynamic boundary: only a value whose type the compiler cannot determine (an unannotated parameter, a call through an unresolved function value, a receiver whose type is unknown, a closure without a declared result type) is gradual. A dynamic value never replaces a known type, so an invalid typed program cannot pass because an internal type was turned into a dynamic one
- dispatch: NEXORA has no overloading; a duplicate function or method is `NXL2005`. A method call on a receiver that does not declare the method is a run-time error by design (method dispatch is dynamic), while the arguments of a declared method are checked statically

See `specifications/language-specification.md` §19.5.

## Phase 1 — executable semantics (errors + strings)

Implemented end-to-end (lowered in `nir.rs`, executed by the VM and the
JavaScript backend, tested in `language_frontend_tests.rs`):

- string interpolation: `"hi ${name}, 1+2=${1 + 2}"` (any value converts via `ToString`; `Void` is rejected with NXL2006)
- string concatenation: `"a" + "b"` (source-level `+` on `String` operands)
- `throw <value>` — raises any value as an exception
- `try { } catch e { }` — bare catch binds the value
- `try { } catch e: Int { }` — annotated catches match the runtime type name (`Int`/`Bool`/`String`/`Void`, a bare `Array`, and nominal types); no match rethrows. `catch e: Float` is rejected with `NXL2014` because a whole-number float reports as `Int` on both backends
- `finally { }` — runs on normal, caught, and uncaught paths
- runtime errors (e.g. division by zero, calling an undefined function) are catchable values; uncaught failures exit non-zero as `runtime error: <value>` (NXL9001)
- limits (NXL2007/NXL2013 with explicit messages): `return`/`break`/`continue` across a `try` boundary; a catch after a bare catch; `try`/`catch` in the Rust backend (the VM supports them)

Parsed but not lowered: `yield`, `unsafe` (syntax only, no semantics), and `null`. Struct/class/enum/actor semantics, `impl` methods, modules, and async/spawn are implemented in the later phases below.
## Phase 2 — iteration + data (VM authoritative; JS backend for the documented subset)

Implemented end-to-end in `nir.rs`/`vm.rs`/`backend.rs` (JS), tested in
`language_frontend_tests.rs`:

- `for x in n` iterates `0..n`; `for x in arr` iterates elements; anything
  else throws a catchable "not iterable" error at runtime
- arrays: `[1, 2]` literals (uniform element types; mixed literals rejected
  with NXL2001), `a[i]` reads (catchable out-of-bounds), `a[i] = v` and
  `a[i] += v` writes through `mut` bindings (value semantics: the binding is
  rebound to the updated copy)
- structs: `User { name: "Ada"; }` construction validates exact fields and
  field types; `u.name` reads (catchable unknown field); `u.name = v` writes
  through `mut` bindings; struct fields separate with `;`, not `,`
- enums: `Color.Red`, `Choice.Some(1)` (arity and payload types validated);
  structural `==`/`!=`
- `match` runs only the first matching arm: literals, `_`, bindings, guards,
  `|` alternatives (literal-only), enum variants (`Red()`, `Some(x)` with
  typed payload bindings — a bare `Red` binds, use `Red()` to match),
  struct patterns (`Point { x: 1, y: q }`); statically provable type
  mismatches are NXL3001, dynamic values fall through
- gradual operators: `Unknown`-typed values (untyped params, dynamic reads)
  allow arithmetic/comparison/equality with runtime checking; statically bad
  combinations still fail with NXL2001; `%` works on integers
- limits: set/tuple literals, tuple/array patterns, bindings in
  `|`-patterns, nested compound patterns beyond one level, `new`, `?.`,
  `for-in` and `try` in the Rust backend. `for-in` loops are emitted natively
  by the JavaScript backend (Phase 6)

## Phase 3 — objects + methods (VM authoritative; JS backend for the documented subset)

Implemented end-to-end in `nir.rs`/`vm.rs`/`backend.rs` (JS), tested in
`language_frontend_tests.rs`:

- classes: `class Counter { let count: Int = 0; fn inc() { ... } }`;
  construction is `Counter()` (auto-constructor from constructor parameters
  plus field defaults) or `Counter(args)` through `init` (arity validated)
- methods: `u.greet("hi")` dispatches dynamically on the receiver's runtime
  type; receiver mutations persist for variable receivers (value semantics:
  aliases do not share state); unknown methods throw a catchable
  `unknown method 'm' on type 'T'`; `self` is passed mutably into every
  method (rebinding `self` itself is rejected)
- `impl` blocks add methods to any nominal type
  (`impl S { ... }`, `impl Greeter for S { ... }`); `interface`/`trait`
  satisfaction is validated (missing/arity-mismatched methods fail loudly)
- generic methods: `impl` blocks may declare type parameters or name an
  instantiation (`impl Box<T> { ... }`, `impl Greeter for Box<Int> { ... }`),
  and a call on a generic receiver is instantiated at the receiver's type
  arguments (Module 3.1, A3)
- actors construct and call synchronously like classes (async dispatch is a
  later phase); enum/struct values accept `impl` methods too
- struct patterns also match class/actor instances read-only
  (`case Person { name: n } => ...`)
- JS backend emits `Type$method` functions plus a method registry with the
  same `[return, self]` write-back protocol as the VM
- limits: `new`, static/singleton calls on types, `?.`, first-class method
  values, inheritance, method calls in the Rust backend. Generic structs and
  generic enums are supported; generic constraints are covered above and in
  `specifications/language-specification.md` §12.

## Phase 4 — modules (multi-file programs)

Implemented in `project.rs`/`nir.rs`/`hir.rs`, tested in
`language_frontend_tests.rs` (`project_tests`):

- layout: `import app.math` loads `src/app/math.nxl` next to the entry
  file (only the named file loads; no package files); `as` renames the
  alias; `from app.math import add` binds `add` directly
- access: `math.add(..)` via alias, `app.math.add(..)` via full path
  (longest match wins); types, enum variants, and constructors resolve the
  same way (`math.User { ... }`, `math.User(..)`, and `math.Color.Red` all
  resolve through module-qualified paths, and `app.math.Box<Int> { value: 1 }`
  is a qualified generic construction); from-imported nullary variants read as
  values
- linking: entry keeps the root namespace; other modules own `p::Name`
  (`#` stays reserved for methods); diamonds load once in dependency
  order; cycles fail with NXL2002; missing files are tolerated (use sites
  fail with NXL2002, like single-file mode)
- `nxl run`/`build`/`check` are project-aware through the entry file;
  `nxl test` files stay self-contained; `catch e: T` resolves `T`
  through imports
- limits: no relative imports, no privacy (everything public), module
  globals need bare names, no re-exports; the standard library is exposed
  through `std.<module>` imports (see "Standard library" below)
- module-name rules (Module 3.1, A2): `module <path>;` in a file must name
  that file's module (the entry file may not declare one); the `::` and `.`
  path spellings are the same spelling; a selected import must name a
  declaration or enum variant the imported module actually declares;
  ambiguous selected imports and duplicate module aliases are rejected;
  a selected import colliding with a declaration in the importing file is
  rejected, so shadowing cannot change a type identity silently; an
  imported function is never treated as a type (unknown type, NXL2004); the
  canonical type spelling is `module::Type`.

## Phase 5 - concurrency (VM threads; JS honest errors)

Implemented in `nir.rs`/`vm.rs`, tested in `language_frontend_tests.rs` (concurrency tests). Threads run NXL functions; each thread has isolated state (globals included) so programs are data-race-free by construction; threads share values through channels only:

- `spawn f(args)` runs a function on a worker thread and returns a task handle; `spawn obj.method(args)` too (receiver cloned in); anything else evaluates now and wraps in a completed task
- `await t` blocks until the task completes; task failures re-raise catchably (`task failed: ...`); awaiting a plain value returns it
- tasks expose `t.is_done()` (non-blocking completion check) and `t.timeout(ms)`: the latter returns a handle to the same task whose awaits give up after the budget with the catchable timeout error `error[NXL11018]: await on task#N timed out after Nms`. A timed-out task keeps running — the timeout bounds the wait, not the work (see "Cancellation" below)
- `channel()` creates a queue: `c.send(v)` never blocks, `c.recv()` blocks until a value arrives or the channel closes (catchable on closed+empty), `c.recv_timeout(ms)` bounds the wait (catchable `error[NXL11018]: channel#N recv timed out after Nms`; nothing is consumed), `c.is_closed()` reports the close signal (a polled cancellation check), `c.close()` seals it; `for v in ch` streams until close
- `std.concurrency.sleep(ms)` parks the calling worker thread for the given milliseconds (negative or over one hour is a catchable error); the module is VM-only like `std.http`, so the JS and Rust backends refuse it with NXL2007
- cancellation is cooperative: close the channel a worker polls (`is_closed()`/blocked `recv()` unblocks), or bound the wait with `timeout`/`recv_timeout`; there is no preemption — the end-of-run reaper joins every spawned task to real completion, so workers must be written to terminate (poll a cancellation channel, use bounded loops)
- `async { ... }` snapshots visible bindings by value, runs as a worker function, and returns its task; `async fn` is a marker (plain function otherwise)
- actors construct with a `mailbox` channel field (`a.mailbox.send(..)` / `a.mailbox.recv()`); methods stay synchronous: an actor loop is `while true` over the mailbox inside a spawned task
- the run joins outstanding tasks before exiting (first background failure fails the run); awaiting cycles and never-completing tasks hang: always close channels and await
- limits: no `select`, no cancellation tokens as values, no shared mutable state (by design), JS/Rust backends reject async with NXL2007 (channel construction emits a stub so sync actor use still compiles to JS); full model, rules, and benchmarks in `docs/22-concurrency.md`

## Phase 6 - backend control flow

The VM stays authoritative; the JavaScript backend now emits real control flow, so `nxl run` (VM) and the emitted Node.js program agree on loops:

- `while` lowers to a labelled `while (true)` with the condition as `if (!cond) break`; `continue`/`break` become labelled `continue`/`break`
- `for ... in` lowers to a native `for (const __nxl_item of __nxl_iter(seq))`; an `Int` counts `0..n-1`, an array yields its elements, anything else throws `"X is not iterable"` exactly like the VM
- nested loops, loops inside functions and class methods, loops inside `try`, `return` from a loop, and `if` inside a loop all emit natively (each case is checked against the VM by the test suite)
- a name now owns its JavaScript variable, so a rebinding read inside a loop or a function sees the current value (this also fixed stale reads of loop counters)
- loops are recovered from loop metadata recorded by lowering (`Function::loops`), not by guessing at the CFG; control flow outside that shape is refused with NXL2007 instead of mis-emitted

Rust target (`compile_native`): `throw` becomes a panic carrying the rendered message, and `try`/`catch`/`finally` emit `catch_unwind` with a `finally` block that runs on both paths (an uncaught error still propagates). Generated Rust is compiled and executed by the test suite when `rustc` is available. Everything else - branching, loops, `for ... in`, composites, methods, match patterns, concurrency, `catch e: Type`, and standard-library calls - is refused with NXL2007 and a pointer to a working target instead of silently dropping code.

## C-ABI extern blocks (VM only)

A top-level `extern` block declares C functions from a dynamically linked library; calls then look like ordinary NXL calls:

```
extern "kernel32.dll" {
    fn GetTickCount64() -> Int;
    fn lstrlenA(s: String) -> Int;
    fn ticks() -> Int as "GetTickCount64";   // alias the C symbol
}
print(lstrlenA("hello"));
```

- Scalar types only: `Int` (`int64_t`), `Float` (`double`), `String` (NUL-terminated `const char *`), `Bool` (0/1 integer class); no `-> T` means `void`. At most four parameters.
- Declarations are order-independent (all files' extern blocks register before lowering) and must be top-level; the NXL-visible names must be unique.
- Runtime failures — unloadable library (`NXL11013`), missing symbol (`NXL11014`), bad argument such as an interior NUL byte (`NXL11015`), NULL string return (`NXL11016`) — are catchable: `try { ... } catch e { print(e); }` receives `"error[CODE]: message"`.
- VM only: the JS and Rust backends reject foreign calls with NXL2007. The signature is trusted exactly like linking a native binary (see `12-security.md`); the compiler catches arity/type mismatches statically (`NXL2001`, `NXL2009`) but cannot verify a library's real C prototype.

## Standard library (implemented subset)

Implemented in `stdlib.rs`, resolved by `nir.rs` (`lower_builtin_call`),
executed by `vm.rs`, and mirrored by the JavaScript backend for every module
except the VM-only ones; tested in `language_frontend_tests.rs` (the
`stdlib_*` tests run every function on the VM and on emitted Node.js and
require identical output) and, for the collection operations, in
`programme_b_p11_tests.rs`, `programme_b_p12_tests.rs`, `programme_b_p13_tests.rs`, `programme_b_p14_tests.rs` and `programme_b_p15_tests.rs`.

Status: `std.strings`, `std.math`, `std.collections`, `std.json`,
`std.crypto` and `std.nuf` are Implemented on both the VM and the JavaScript
backend. `std.http`, `std.networking`, `std.concurrency` and `std.db` are
Implemented on the VM only. The other `std` modules are internal Rust APIs,
not NXL builtins (see the last bullet).

- Names come from imports: `import std.math;` exposes `std.math.sqrt(..)`
  (also `math.sqrt(..)` once aliased), and `from std.strings import len` binds
  `len` directly. A user declaration with the same bare name still wins.
- `std.strings` (16 functions): `to_upper`, `to_lower`, `trim`,
  `trim_start`, `trim_end`, `len` (code points, not bytes), `is_empty`,
  `contains`, `starts_with`, `ends_with`, `replace`, `repeat`, `reverse`,
  `substring`, `parse_int`, `parse_float`.
- `std.math` (23 functions, all `Float`): `sqrt`, `cbrt`, `exp`, `ln`,
  `log2`, `log10`, `floor`, `ceil`, `round` (half away from zero), `trunc`,
  `sin`, `cos`, `tan`, `asin`, `acos`, `atan`, `atan2`, `pow_float`,
  `to_radians`, `to_degrees`, `is_nan`, `is_infinite`, `is_finite`.
- `std.collections` (17 functions): `length(collection)`,
  `is_empty(collection)`, `contains(list, value)`, `append(list, value)`,
  `concat(left, right)`, `join(list, separator)`, `reverse(list)`,
  `map(list, function)`, `filter(list, function)`, `empty_map()`,
  `insert(map, key, value)`, `get(map, key)`, `get_or(map, key, fallback)`,
  `contains_key(map, key)`, `remove(map, key)`, `keys(map)` and
  `values(map)`. The array *is* the list value; there is no `std.list` module
  and no `List<T>` type. A map is a String-keyed dictionary written
  `{ "key": value }`; `Map<K, V>` is its static type. The operations are
  functional: `append`, `concat`, `reverse`, `map`, `filter`, `insert` and
  `remove` return a new collection and leave their argument unchanged.
  `append`/`concat`/`reverse`/`filter` preserve the element type, and
  `append`/`concat` reject a value that cannot be an element of the input
  list (NXL2001). `contains` compares structurally. `length`/`is_empty`
  accept a list or a map. Map values are homogeneous, map keys must be
  strings, a missing key in `get` is a catchable error (`NXL11018`), and map
  equality is order-independent. A non-list or non-map argument is a
  catchable error (`NXL11012`). `filter` requires a `Bool` result; a callback
  whose parameter or result is wrong fails as a catchable runtime error,
  because the language has no function type to check at compile time. `map`
  and `filter` are executed by the runtime in both backends (the Rust standard
  library cannot call an NXL closure), and the two backends agree on both
  results and errors.
- `std.json` (2 functions): `parse(text)` and `stringify(value)`. JSON objects
  map onto maps and JSON arrays onto lists, so a parsed document is an
  ordinary value that the `std.collections` operations can read. Numbers that
  fit in `Int` parse as `Int`; other numbers parse as `Float`. An invalid
  document or trailing data is a catchable error (`NXL11006`). Keys are
  strings, so documents round-trip as maps and key order is preserved on
  parse and stringify. NaN and infinite `Float`s serialise as `null`.
- `std.nuf` (13 functions): `request(method, path)`, `with_query(request,
  name, value)`, `with_body(request, body)`, `with_cookie(request, name,
  value)`, `with_header(value, name, value)`, `response(status, body)`,
  `json_response(status, value)`, `error_response(status, message)`,
  `redirect(path)`, `header(value, name)`, `query(request, name)`,
  `cookie(request, name)` and `json_body(request)`. Request and response
  values are ordinary maps, and a response map (`{ status, body, headers }`)
  has the same shape `std::http` returns, so a dynamic member read and the
  `std.collections` operations both work on it. All of them are pure
  transforms: no network I/O is performed, so both backends run them. Header
  lookups are case-insensitive, and `with_header` replaces a header
  case-insensitively rather than appending. A missing header, query
  parameter or cookie is a catchable error (`NXL11012`); an invalid JSON
  body is a catchable error (`NXL11006`). Pure data transforms with no
  blocking I/O, so this module is not VM-only.
- `std.db` (6 functions, **VM-only**): `open(dir)`, `query(handle, sql, ...params)`,
  `execute(handle, sql, ...params)`, `script(handle, sql)`, `close(handle)`
  and `std::db::sql_null()`. Opens the database configured by the
`[database]` section of
  `dir/nxl.toml` (`sqlite` is bundled; `postgres`/`mysql`/`mariadb` route to
  the same NDB layer), and returns an integer handle. `query` returns the
  rows as a list of maps keyed by column name; `execute` returns the
  affected-row count; `script` runs a multi-statement DDL script. SQL
  parameters are passed inline, like `print`'s arguments: `std.db.query(h,
  "SELECT * FROM learners WHERE score > ?", 40)`. `Int`/`Float` bind as
  numbers, `Str` binds as text, `Bool` binds as `1`/`0`, and
  `std::db::sql_null()` binds as SQL `NULL` (an inline list cannot be a homogeneous array literal, so
  parameters are variadic rather than a list). Cell values are text: SQL
  `NULL` is the string `"NULL"` and integers arrive as decimal strings —
  `std::strings::parse_int`/`parse_float` convert them. An unknown handle,
  a missing `nxl.toml`, or a driver failure is a catchable error
  (`NXL11019`); a parameter value that is not bindable is `NXL11011`. The JavaScript
  backend rejects these calls at compile time (NXL2007) because there is no
  synchronous database API in Node.
- `std.crypto` (5 functions, all `Str` -> `Str`): `sha256_hex`,
  `hex_encode`, `hex_decode`, `base64_encode`, `base64_decode`. Every
  function operates on the UTF-8 *bytes* of its input, so multi-byte
  characters hash and encode identically on both runtimes. `sha256_hex`
  uses the vetted `sha2` crate; hex and base64 are plain encodings. The
  `*_decode` functions return a catchable error on malformed input or
  bytes that are not valid UTF-8.
- `std.http` (3 functions, **VM-only**): `get(url)`, `post(url, body)`,
  and `header(response, name)`. The first two return a `Map` with `status`
  (Int), `body` (Str), and `headers` (Map), read with field access
  (`r.status`) or with `header`, which matches names case-insensitively
  (`header(r, "content-type")`) because dashes are not valid field
  identifiers. `post` sends its body as `application/json; charset=utf-8`.
  This is a hand-rolled blocking HTTP/1.1 client: only `http://` URLs work
  (`https://` fails with a catchable error naming the missing TLS
  support), redirects are returned rather than followed, bodies larger
  than 8 MiB are rejected, and connect/read are bounded by 10-second
  timeouts. Failures use the catchable code `NXL11012`. Responses are
  data: a `404` is a normal result, not an error.
- `std.networking` (2 functions, **VM-only**): `resolve(host)` returns
  the platform resolver's addresses as a list of strings (iterable with
  `for`), and `tcp_probe(host, port, timeout_ms)` reports whether a TCP
  connection succeeds in time. Unusable ports or timeouts are catchable
  errors (`NXL11012`), not `false`.
- `std.concurrency` (1 function, **VM-only**): `sleep(ms)` parks the calling
  worker thread; negative values or values over one hour are catchable
  errors.
- VM-only means the JavaScript backend rejects them at compile time with
  NXL2007 ("needs the VM (`nxl run`)"): Node and browsers have no
  synchronous fetch, DNS or blocking sleep, so there is nothing to mirror.
  Tests for HTTP and networking live in `http_tests.rs` and run against a
  local test server only - the suite never touches the network.
- Calling convention: arity is checked at compile time (a wrong count is
  NXL2002); argument *types* are checked at run time, so a mismatch is a
  catchable error rather than a compile failure. `Int` promotes to `Float`
  for math functions.
- Both runtimes agree exactly: `len` counts code points, `round` rounds half
  away from zero, `substring` uses character indices, and `replace` replaces
  every occurrence.
- Not yet exposed as builtins: the other `std` modules - `env`,
  `process`, `fs`, `time`, `random`, `testing`, and so on - are internal Rust
  APIs; calling one fails with NXL2002 rather than resolving to a stub. The
  Rust target rejects all standard-library calls with NXL2007; the JavaScript
  target rejects only the VM-only modules above.

## Module 3.0 type-identity limitations

The following behaviours are intentional and covered by regression tests in
`compiler/tests/module_3_0_gate2_tests.rs`.

- **Nominal aliases.** `TypeAlias` declarations are transparent for type
  checking: `type UserId = Int` accepts an `Int`, and `type Pair<T> = Box<T>`
  expands inside explicit generic arguments. They do not create runtime types;
  a value keeps the identity of its transparent target. Alias cycles are
  stopped by a fixed expansion depth. Alias expansion applies in the module that
  declares the alias and now also across module boundaries (Module 3.1, A2): an
  alias imported from another module expands where it is written.
- **Reserved primitive names.** A `type` declaration or alias whose final name
  segment is `Int`, `Float`, `Bool`, `String` or `Void` is rejected with
  `NXL3003`; a user type with a primitive name cannot be distinguished from a
  primitive at runtime.
- **Tuples and sets.** Tuple annotations are resolvable but tuple values
  and tuple runtime support are not implemented. Set literals are not
  implemented. Unsupported value construction fails closed.
- **Maps.** `Map<K, V>` is a supported String-keyed runtime container. Map
  literals (`{ "k": v }`) and `std.collections` map operations are implemented
  for homogeneous values with String keys; non-string keys and heterogeneous
  value types are rejected.
- **`Option` / `Result` are annotation-only.** They resolve, nest and
  round-trip through diagnostics, but NXL has no option/result constructors in
  this phase and no runtime representation for them.
- **Catch annotations.** Supported runtime identities are `Int`, `Bool`,
  `String`, `Void`, a bare `Array`/`List`, `Task`, `Channel`, and nominal
  struct/enum/class types (including module-qualified names).
  `Float` catches are rejected because the JavaScript backend cannot distinguish
  a whole-number float from `Int`; catch numeric errors with `Int` or use a
  bare catch. Generic, nested, array-element and reference catch annotations
  are rejected because runtime type names cannot distinguish them. A user type
  whose short name shadows a primitive (`Int`, `Float`, `Bool`, `String`,
  `Void`) is rejected in catch position for the same reason.
- **Runtime type identity.** The VM and JavaScript backends compare nominal
  runtime type names, which are fully qualified (`app::errors::AppError`).
  Primitive identity is preserved for `Int`, `Bool`, `String` and `Void`.
  A whole-number `Float` reports as `Int` on both backends (JavaScript numbers
  cannot distinguish them); `catch e: Float` is rejected because it cannot be
  made reliable across the two backends.
- **Intentional type erasure.** Generic parameters are erased in runtime values;
  `Box<Int>` and `Box<String>` share the nominal `Box` runtime name. Identity
  fingerprints are used for compile-time checking only. A fingerprint collision
  produces the explicit `NXL3002` diagnostic instead of reusing another
  instantiation's arguments. Two declarations whose hashed identities collide
  also fail with `NXL3002` (never a false duplicate-declaration error).

## Module 3.1 (A2) — canonical names, namespaces and module resolution

Implemented in `compiler/src/{parser,hir,nir,project}.rs` with regressions in
`compiler/tests/module_3_1_a2_tests.rs` (the Module 3.0 Gate 2 suite is unchanged
and still passes in full).

- One authoritative canonical naming model: the canonical type spelling is
  `module::Type` (`app::math::Box`). Both `a.b` and `a::b` spellings name one
  identity in type annotations, paths and `impl` targets, so a dotted form and a
  `::` form cannot converge to different names.
- Module-qualified declarations resolve consistently: `import app.math;` exposes
  the module's functions and types under the module namespace, and
  `app.math.add(..)` / `app::math.add(..)` are the same call. Qualified
  constructions are supported too (`app.math.Box<Int> { value: 1 }`).
- Imports and aliases resolve deterministically: a selected import
  (`from app.math import Box`) names the declaration, an aliased whole import
  (`import app.math as m`) rewrites both `m` and the full path, and a duplicate
  module alias or an ambiguous selected import is rejected with `NXL2002`
  instead of silently picking one.
- Nested module paths resolve precisely: `app.core.math.add(..)` and
  `import app.core.math;` + `math.add(..)` name the same declaration; circular
  imports fail with `NXL2002`.
- Cross-module types/functions/impls resolve: an imported generic alias expands,
  a cross-module `impl` for an imported type satisfies a bound, and a bare
  imported function name is never treated as a type.
- No silent identity change from shadowing: a selected import that collides with
  a declaration in the importing file is rejected with `NXL2002`, and an
  imported function is not promoted to a nominal type (unknown type, `NXL2004`).
- Diagnostics: unknown names carry help — an unknown module type or function use
  points at the expected module file, a close unknown name is suggested, and a
  cross-module unknown function reports the declaring module.
