# NXL Language Specification

> **Status (Programme C2 Phase 1 reconciliation).** This is the *design*
> specification. It states intended semantics, not implemented ones. What the
> compiler actually accepts and executes is recorded in
> [language-conformance.md](language-conformance.md) (with machine-checked IDs
> executed by `compiler/tests/conformance_tests.rs`) and per backend in
> [backend-capability-matrix.md](backend-capability-matrix.md). The implemented
> subset is summarised in [../docs/04-language-reference.md](../docs/04-language-reference.md).
> Do not read a construct here as implemented unless the matrix says so.

## 1. Purpose

NXL is the primary language of the NEXORA platform. It is designed to unify application logic, database access, async execution, UI composition, cross-platform runtime behavior, and foreign interop under a single language model.

NXL is intentionally not a literal copy of existing languages. It adopts useful ideas from established ecosystems while retaining a distinct syntax and semantics.

## 2. Design Goals

- readability and concise authoring
- type safety and explicit semantics
- predictability across native, web, and embedded targets
- support for async, concurrent, and distributed programs
- database-first development ergonomics
- clear interoperability boundaries with foreign systems
- strong tooling support and compiler diagnostics

## 3. Lexical Model

### 3.1 Keywords

The following reserved words are core to the language:

```
let const mut ref borrow unsafe
fn async await spawn actor channel
if else match when case
for while loop break continue
return yield try catch finally throw
module import export from as
struct class interface trait enum
impl type use where
true false null
new in is and or not
```

`use` is reserved but carries no syntax yet: imports are written with
`import` and `from … import`.

### 3.2 Identifiers

Identifiers begin with a letter or underscore and continue with letters, digits, or underscores.

```text
identifier := letter_or_underscore { letter_or_digit_or_underscore }
```

Identifiers are case-sensitive.

### 3.3 Comments

```nxl
// single-line comment
/* multi-line comment */
```

Comments are ignored by the compiler except as metadata for tooling and documentation.

### 3.4 Strings

NXL supports:

- single-quoted strings
- double-quoted strings
- raw strings for embedded text
- multiline strings
- interpolation in string literals

```nxl fragment
"hello"
'hello'
`raw text`
"User: ${name}"
```

### 3.5 Numbers

NXL supports integer, floating-point, and numeric literal conventions.

```nxl
42
-10
3.14159
1_000_000
0xFF
0b101010
```

## 4. Types

### 4.1 Primitive Types

Implemented: `Int`, `Float`, `Bool`, `String`, `Void`.

Not implemented: `Char`, `Byte`, `Date`, `Time`, `Duration`. This
specification reserves the names, but the compiler does not accept them as
type annotations today; an annotation using one is reported as an unknown type
(`NXL2004`). Character and single-quote *literals* are parsed, but they are
strings, not values of a distinct `Char` type.

### 4.2 Composite Types

- arrays — Implemented (`Array<T>` and `[T]` annotations, literals, indexing,
  iteration; element type is checked)
- tuples — Parsed but not lowered (no tuple values or destructuring)
- maps / dictionaries — Implemented (`Map<String, V>` annotations, map
  literals, the `std.collections` map operations, key iteration, and
  order-independent equality; value type is checked)
- sets — Parsed but not lowered
- structs — Implemented (construction, field reads/writes, patterns)
- enums — Implemented (variants, payloads, matching)
- classes — Implemented (auto-constructor, methods, mutation)
- traits / interfaces — Partially implemented: declarations and method
  contracts are checked, `impl Trait for Type` works, and call-site bounds are
  enforced (see §12); there are no trait-typed values or trait objects
- option/result types — Partially implemented: `Option<T>`, `Optional<T>` and
  `Result<T, E>` are recognized as type annotations with structural identity,
  but there is no construction syntax, pattern, or runtime representation for
  them yet

### 4.3 Type Syntax

```nxl
let count: Int = 10
let name: String = "NEXORA"
let values: Array<Int> = [1, 2, 3]
```

Type names may be written with `::` or `.` separators and through an imported
module alias (`app.math.Box<Int>`, `m.Box<Int>` and `app::math::Box<Int>` all
name one identity). `type` declarations are transparent aliases:

```nxl
type UserId = Int
type Pair<T> = Box<T>
```

A nominal alias (`UserId`) does not create a distinct runtime type; an `Int`
satisfies `UserId`. A generic alias is expanded where it is written, including
inside explicit generic arguments (`Pair<Int>` becomes `Box<Int>`). Alias cycles
stop at a fixed expansion depth rather than looping. Alias expansion applies in
the module that declares the alias and through imports: an alias selected from
another module (`from app.box import Pair`) expands in the importing module, so
`Pair<Int>` there names the aliased declaration.

Canonical naming (Module 3.1, A2): the canonical type spelling is
`module::Type` (for example `app::math::Box`). Both `module.Type` and
`module::Type` spellings name one identity, module-qualified declarations and
nested module paths resolve consistently, cross-module implementations and
constructions resolve through the canonical namespace, and imports/aliases
resolve deterministically (ambiguous selected imports and duplicate module
aliases are rejected). A type name that no module in the project declares is an
unknown type (`NXL2004`); an imported function is never a nominal type.

A `type` declaration or alias whose final name segment is `Int`, `Float`,
`Bool`, `String` or `Void` is rejected with `NXL3003`, because a user type with
a primitive name cannot be distinguished from the primitive at runtime.

## 5. Variables and Constants

### 5.1 Variables

Variables are declared with `let` and are immutable by default. Adding `mut`
after `let` makes the binding assignable.

```nxl
let user = "Ada"
let mut age: Int = 32
```

Assignment to a binding that was not declared `mut` is rejected; the compiler
does not silently promote it.

### 5.2 Constants

Constants use `const` and are immutable. They are currently lowered as
immutable bindings; there is no constant folding or compile-time evaluation, so
initializers still run at the point of declaration.

```nxl
const PI = 3.14159
```

## 6. Ownership and References

NXL keeps ordinary assignment simple: values are copied unless ownership is
transferred explicitly. References are also explicit and are never implicitly
dereferenced.

```nxl fragment
let x = value          // owned binding
let y = move x         // explicit ownership transfer; `x` is unusable afterwards
let a = borrow x       // immutable reference (&T)
let b = ref x          // immutable reference (&T)
let c = borrow mut x   // mutable reference (&mut T)
let d = ref mut x      // mutable reference (&mut T)

print(*a)              // read through a reference
*c = new_value         // write through a reference
```

Rules:

- Assignment copies the value. `move x` transfers ownership out of `x`; using
  `x` before it is reassigned is an error (`NXL2016`).
- A reference is non-owning. It may be read with `*r`, written with `*r = v`,
  held in a local binding, and passed to a function parameter typed `&T` or
  `&mut T`. Direct place updates through a mutable reference
  (`(*r).field = v`, `(*r)[i] = v`) update the owner; deeper paths such as
  `(*r).inner.field = v` are rejected rather than silently dropped.
- Borrows are lexical: a borrow lasts until the end of the block that created
  it. There is no non-lexical lifetime inference.
- Several immutable borrows of the same binding may coexist. A mutable borrow
  is exclusive: no other borrow, read, write, or move of the owner is allowed
  while it is active. Conflicts are reported as `NXL2015`.
- The owner must be mutable to be borrowed mutably (`let mut`).
- A reference may not escape the borrow scope. Returning a reference, storing
  one in a struct field, enum payload, array literal or array element, or
  capturing one in a closure or `async` block is reported as `NXL2017`. This
  applies to reference annotations as well as to inferred reference values.
- Borrowing is limited to plain variable bindings. Borrowing a field, an array
  element, or a temporary is intentionally unsupported and produces a
  diagnostic.
- Reference parameters are borrowed for the duration of the call, so the
  lexical borrow at the call site lasts until the end of the enclosing block.
  Return values are owned values; returning a reference is rejected.
- A reference argument may only be passed to a slot whose *declared* type is a
  reference (`&T` or `&mut T`). Passing one to an unannotated generic
  parameter, a dynamically typed parameter, a value produced by an unresolved
  dynamic call, or any other untrackable slot is rejected with `NXL2017`. The
  declared slot type decides, not the substituted one: inside
  `fn id<T>(x: T)`, `T` bound to `&Int` is still untrackable, because the body
  was lowered without reference semantics. This rule applies to direct calls,
  generic calls, method calls, indirect/closure calls, and closure bodies.
- There are no lifetime parameters and no unsafe escape hatch in the current
  type checker. Unsafe code is parsed as syntax only and has no semantics yet.

Passing these checks is not, by itself, a proof of memory safety. The checker
reasons about lexical scopes and binding names; it does not perform alias
analysis through aggregates, FFI, or concurrent shared state. Type-erased
dynamic paths (channel sends through an `Unknown`-typed receiver, FFI calls,
`Unknown`-typed builtins) are outside the escape analysis: the runtime keeps a
borrowed cell alive, so this cannot dangle, but it is not covered by the lexical
guarantee above.

## 7. Functions and Closures

### 7.1 Function Declaration

```nxl
fn add(a: Int, b: Int) -> Int {
    return a + b
}
```

### 7.2 Expression-bodied Functions

```nxl
fn square(x: Int) -> Int => x * x
```

### 7.3 Closures

```nxl
let multiply = fn (a: Int, b: Int) -> Int {
    a * b
}
```

Closures capture lexical state and may be passed as first-class values.
Closure bodies receive the same ownership, borrow and escape checks as named
functions; capturing a reference is rejected with `NXL2017`, and a reference
parameter passed to an untrackable closure slot is rejected the same way.

## 8. Control Flow

### 8.1 Conditions

```nxl fragment
if condition {
    // body
} else if otherCondition {
    // alternate
} else {
    // fallback
}
```

### 8.2 Loops

```nxl fragment
for item in items {
    print(item)
}

while condition {
    update()
}
```

### 8.3 Break and Continue

```nxl fragment
for value in collection {
    if value == 0 {
        continue
    }
    if value > limit {
        break
    }
}
```

## 9. Pattern Matching

Pattern matching is a first-class control flow construct.

```nxl fragment
match value {
    case 0 => "zero"
    case 1 | 2 => "small"
    case _ => "other"
}
```

Pattern matching supports:

- literal patterns — Implemented
- enum patterns — Implemented, including typed payload bindings
- tuple patterns — Parsed but not lowered
- struct patterns — Implemented (one level of compound pattern)
- wildcard defaults — Implemented
- `|` alternatives — Implemented for literal alternatives only; bindings
  inside an alternative are not supported
- guards — Implemented

Nested compound patterns beyond one level and array patterns are parsed but
not lowered. The `match` **statement** form is implemented; the `match`
**expression** form (`let x = match v { … }`) is parsed but not lowered
(`NXL2007`).

## 10. Modules and Imports

```nxl fragment
module http

import std.io
import app.models.user as user
from app.db import UserRepository
```

Rules:

- modules are named namespaces
- imports are explicit
- exports are declared intentionally
- package boundaries are enforced by the module system

## 11. Structs, Classes, Traits, Interfaces

### 11.1 Structs

```nxl
struct User {
    id: Int
    name: String
}
```

### 11.2 Classes

```nxl
class Person {
    let name: String

    fn init(name: String) {
        self.name = name
    }
}
```

A class is constructed by call syntax (`Person("Ada")`). The `new` expression
(`new Person("Ada")`) is parsed but not lowered (`NXL2007`): it would be a
second spelling of the same construction.

### 11.3 Traits and Interfaces

```nxl
trait Printable {
    fn print() -> String;
}

interface Repository<T> {
    fn save(item: T);
}
```

Implementation status: declarations, `impl Trait for Type` blocks and
`interface`/`trait` method contracts are checked, and `impl` methods dispatch.
There is no inheritance, no trait object, and no type-level privacy; every
declaration is public. Generic constraints are described in §12.

## 12. Generics

```nxl
fn identity<T>(value: T) -> T {
    return value
}
```

Type arguments may be written explicitly (`identity<Int>(1)`) or inferred from
arguments and struct/enum payloads. Generic substitutions apply to signatures,
fields, payloads and annotations; the compiler does not monomorphize code, so a
generic body is checked against erased parameters.

Constraints use a trailing `where` clause:

```nxl
interface Greeter { fn greet() -> String; }

fn keep<T>(value: T) -> T where T: Greeter {
    return value
}
```

- The constrained name must be one of the function's declared type parameters.
- Each bound must name a declared `trait` or `interface`; unknown, non-trait,
  self-referential and duplicate constraints are rejected with `NXL2014`.
- Bounds are enforced at every explicit or inferred instantiation using the
  program's `impl Bound for Type` blocks. A missing implementation is
  `NXL2014`; it is never silently accepted.
- Inline bounds (`<T: Bound>`) are not supported and produce `NXL1001` with a
  help message pointing at the `where` form.
- Constraints on a type declaration (`struct Box<T> where T: Bound`) are
  rejected with `NXL2014`, because no code path enforces them.

### 12.1 Generic methods

An `impl` block may declare type parameters, implement a trait for a generic
type, or implement a trait for one instantiation:

```nxl
struct Box<T> { value: T }

impl Box<T> {                       // generic implementation
    fn get() -> T { return self.value }
}

interface Greeter { fn greet() -> String; }

impl Greeter for Box<T> {           // generic trait implementation
    fn greet() -> String { return "hello" }
}
```

A trait may be implemented for one instantiation as well, in a separate
program (a type has one method of a given name):

```nxl
struct Box<T> { value: T }

interface Greeter { fn greet() -> String; }

impl Greeter for Box<Int> {         // implementation for one instantiation
    fn greet() -> String { return "hello" }
}
```

- The type list written on an `impl` head is read as instantiation arguments
  when its names are types the program already knows (`Box<Int>`), and as type
  parameters of the `impl` otherwise (`Box<T>`). The same rule applies to the
  trait head (`impl Repository<Int> for Repo`).
- A method of a generic `impl` inherits the type parameters its own
  annotations mention; a method that declares its own type parameters keeps
  those exclusively.
- The number of type parameters of an `impl` must match the type it
  implements, and the number of instantiation arguments must match the
  instantiated type; a mismatch is `NXL2001`.
- A method call on a generic receiver is instantiated at the receiver's type
  arguments, so `box.get()` on a `Box<Int>` has the result type `Int` and the
  `where` bounds of the method are checked against `Int`. A method call cannot
  carry type arguments of its own (`NXL2014`).

### 12.2 The type model

Five kinds of type are distinguished, and each has one identity rule:

| Kind | Example | Identity |
| --- | --- | --- |
| Type parameter | `T` in `fn f<T>(x: T)` | The parameter name inside its declaration; erased in bodies. |
| Nominal type | `struct Box` | The qualified declaration name. |
| Structural type | `Array<Int>`, `&T`, `Optional<T>` | The shape, including its element type. |
| Type instance | `Box<Int>` | The nominal identity of `Box` plus a fingerprint of the type arguments. |
| Runtime type information | the value's type name at run time | The nominal base name only; the arguments are erased. |

Because the runtime carries the base name only, `Box<Int>` and `Box<String>`
are one runtime type: a `catch` annotation cannot name a generic instance, and
two instantiations of one generic type are not interchangeable by assignment
(`NXL2001`), even though they share a runtime type.

### 12.3 Strategy: type erasure, not monomorphisation

NEXORA uses **type erasure** for generic code and **signature instantiation**
at every call site. It does not monomorphise.

- A generic function, method or `impl` body is lowered once. Inside the body
  the type parameters are dynamic: operators and field reads are checked
  against the erased parameter types, and the concrete checks happen at the
  call sites that instantiate the signature.
- Every call site resolves its own type arguments — written explicitly or
  inferred — and substitutes them into the parameter and return types. The
  substituted types are what the program is checked against.
- There is exactly one strategy in the compiler: no generic body is cloned per
  instantiation, and no generic call is left uninstantiated.

Consequences that follow from this single strategy: a generic body cannot
construct an instance from its own type parameters (`fn make<A>() -> Pair<A>`
is `NXL2014`); a generic method's result type is known at the call site, not
inside the body; and the runtime cannot tell two instantiations of one generic
type apart.

Not implemented: lifetime parameters, associated types, default type
parameters, and constructing an instance of a generic type from the enclosing
function's own type parameters (`fn make<A>() -> Pair<A>` is `NXL2014`).

## 13. Error Handling

NXL uses typed errors and explicit handling.

```nxl fragment
try {
    let x = riskyCall()
    return x
} catch err: DbError {
    log(err)
    throw err
} finally {
    cleanup()
}
```

The language supports:

- `try/catch/finally` — Implemented
- typed exceptions or errors — Partially implemented: an annotated catch
  matches the *runtime type name*. `Int`, `Bool`, `String`, `Void`, a bare
  `Array`/`List`, `Task`, `Channel` and nominal struct/enum/class types
  (including module-qualified names) are supported
- `catch e: Float` — Rejected with `NXL2014`: the JavaScript backend cannot
  distinguish a whole-number float from `Int`, so numeric catches must use
  `Int` or a bare catch
- generic, nested, array-element and reference catch annotations — Rejected
  with `NXL2014`, because runtime type names cannot distinguish them
- `throw` for explicit failure propagation — Implemented (any value)
- `Result<T, E>` and `Option<T>` patterns — Parsed but not lowered; these
  names work as annotations only

## 14. Async and Await

```nxl fragment
async fn fetchData() -> String {
    let response = await http.get("/api")
    return response.body
}
```

Features include:

- `async fn` — Implemented on the VM as a marker over an ordinary function
- `await` — Implemented on the VM; awaiting a non-task value passes it through
- `spawn` for task creation — Implemented on the VM
- `channel` for message passing — Implemented on the VM
- cancellation-aware runtime scheduling — Experimental: cancellation is
  cooperative through closed channels and bounded waits
  (`timeout`/`recv_timeout`); there is no preemption or cancellation token
  value in the language

The JavaScript and Rust backends reject async/concurrency constructs with
`NXL2007` rather than emitting incorrect code.

## 15. Actors and Concurrency

```nxl
actor Counter {
    let count: Int = 0

    fn increment() {
        self.count += 1
    }
}
```

Actors provide:

- isolated state — Experimental: threads have isolated state, but an actor
  called directly from the current thread shares that thread's state
- message-based communication — Implemented through a `mailbox` channel field
  and a `spawn`ed receive loop; there is no built-in actor scheduler
- concurrency boundaries — Implemented on the VM only; JS and Rust reject
  actor constructs with `NXL2007`
- scheduling support — Not implemented as a language feature; scheduling is
  explicit (`spawn`, channels)

## 16. Collections

```nxl
let scores = [1, 2, 3]
```

The array *is* the list value: there is no separate `List<T>` type and no
`std.list` module. The `std.collections` module provides the operations an
application needs over that value:

| Function | Signature | Behaviour |
|---|---|---|
| `length(collection)` | `(Value) -> Int` | number of elements or entries |
| `is_empty(collection)` | `(Value) -> Bool` | whether the collection has no elements or entries |
| `contains(list, value)` | `(Value, Value) -> Bool` | structural membership |
| `append(list, value)` | `(Value, Value) -> Value` | a new list with the value at the end |
| `concat(left, right)` | `(Value, Value) -> Value` | a new list with both lists' elements |
| `join(list, separator)` | `(Value, String) -> String` | elements joined by a separator |
| `reverse(list)` | `(Value) -> Value` | a new list in reverse order |
| `map(list, function)` | `(Value, Function) -> Value` | a new list of `function(element)` |
| `filter(list, function)` | `(Value, Function) -> Value` | the elements the function accepts |

```nxl
import std.collections;

fn main() {
    let double = fn(n: Int) -> Int { return n * 2 };
    let passing = fn(n: Int) -> Bool { return n >= 50 };

    let scores = collections.append([41, 67], 90);
    print(collections.length(scores));                     // 3
    print(collections.contains(scores, 67));               // true
    print(collections.join(collections.filter(scores, passing), ", "));
    print(collections.join(collections.map(scores, double), ", "));
}
```

The operations are functional: `append` and `concat` build a new list and
leave their arguments unchanged, because NXL copies on assignment. Use
`let scores = collections.append(scores, 90);`.

`append` and `concat` preserve the list's element type. A value whose type
cannot be an element of the input list is rejected when the program is
compiled (`NXL2001`), so a `[Int]` cannot silently acquire a `String`.
`reverse` and `filter` preserve the element type too. `map` and `filter`
return a list, but the language has no function type, so the element type of
`map` is not statically known; a callback with the wrong parameter or result
fails as a catchable runtime error, and `filter` requires a `Bool` result.

Indexing (`list[i]`) is bounds-checked: an out-of-range read is a catchable
runtime error. Empty and single-element lists are valid operands of every
operation above. `contains` compares structurally, so `[[1, 2]]` contains
`[1, 2]`.

### 16.1 Maps

A map is a String-keyed dictionary. Its literal form is `{ "key": value }`
and the empty literal `{}` is an empty map:

```nxl
import std.collections;

fn main() {
    let scores = { "ada": 41, "grace": 67 };
    print(collections.length(scores));                 // 2
    print(collections.get(scores, "grace"));           // 67
    print(collections.get_or(scores, "alan", 55));     // 55
    print(collections.contains_key(scores, "ada"));    // true

    let grown = collections.insert(scores, "alan", 55);
    print(collections.length(grown));                  // 3
    print(collections.length(scores));                 // 2
}
```

| Function | Signature | Behaviour |
|---|---|---|
| `empty_map()` | `() -> Value` | an empty map |
| `insert(map, key, value)` | `(Value, String, Value) -> Value` | a new map with the key bound (add or replace) |
| `get(map, key)` | `(Value, String) -> Value` | the value bound to the key; a missing key is a catchable error (`NXL11018`) |
| `get_or(map, key, fallback)` | `(Value, String, Value) -> Value` | the value, or `fallback` when the key is absent |
| `contains_key(map, key)` | `(Value, String) -> Bool` | whether the key is present |
| `remove(map, key)` | `(Value, String) -> Value` | a new map without the key (a missing key is a no-op) |
| `keys(map)` | `(Value) -> Value` | the keys, in insertion order |
| `values(map)` | `(Value) -> Value` | the values, in insertion order |

`length` and `is_empty` accept either a list or a map. The map operations are
functional like the list operations: `insert` and `remove` return a new map
and leave their argument unchanged.

Map values are homogeneous: two different concrete value types in one map
literal, or an `insert` value that cannot join the map's value type, is
rejected when the program is compiled (`NXL2001`). Keys must be strings; a
literal with a non-String key, or a `get`/`insert`/... call with a statically
known non-String key, is `NXL2001`. Two identical literal keys are rejected at
compile time; a computed key is only known at run time, where the last entry
wins. `insert` replaces an existing key in place (the key keeps its position).
Map equality is order-independent: two maps with the same keys and equal
values are equal. `for key in map` iterates the keys in insertion order.

A map's static type is `Map<String, V>` (written as `Map<K, V>`); an empty map
literal or `empty_map()` has the wildcard `Map(0)`, which unifies with any map
type. The map literal lowers to an `empty_map()` call followed by one `insert`
per entry, so it needs no new IR instruction and the verifier needs no new
case.

The set form is part of the grammar but is refused by the compiler
(`NXL2007`); it is shown here as syntax, not as working code:

```nxl fragment
let set = {1, 2, 3}
```

Collection types include:

- arrays — Implemented: a literal, indexing, element assignment, iteration,
  the `std.collections` operations above, and an out-of-bounds read that is a
  catchable runtime error
- lists — Not a distinct type: the array is the list value, and the list
  operations are the `std.collections` functions
- maps / dictionaries — Implemented: a literal, `Map<String, V>` annotations,
  the `std.collections` map operations, key iteration, and order-independent
  equality
- sets — Parsed but not lowered
- tuples — Parsed but not lowered

Map literals lower through the existing builtin-call instruction; set
literals report `NXL2007` rather than being misinterpreted as maps or structs.

### 16.2 JSON values

`std.json` is the bridge between JSON (a wire format) and NXL values. JSON
objects map onto maps and JSON arrays onto lists, so a parsed document is an
ordinary value that the `std.collections` operations can read.

| Function | Signature | Behaviour |
|---|---|---|
| `parse(text)` | `(String) -> Value` | parses a JSON value; an invalid document or trailing data is a catchable error (`NXL11006`) |
| `stringify(value)` | `(Value) -> String` | compact JSON; NaN and infinite Floats serialise as `null` |

```nxl
import std.json;

fn main() {
    let value = std.json.parse("{\"name\":\"nexora\",\"n\":1}");
    print(std.json.stringify(value));   // {"name":"nexora","n":1}
    print(std.json.parse("1") == 1);    // true
    print(std.json.parse("1.0") == 1);  // false — Float is not Int
}
```

Numbers that fit in `Int` parse as `Int`; other numbers parse as `Float`.
Keys are strings, so a JSON object round-trips as a map, and object key order
is preserved on parse and stringify. A member read (`value.name`) resolves at
run time like any dynamic field read; the map operations
(`collections.get(value, "name")`) are the typed path when the key is chosen
at run time.

### 16.3 HTTP request and response values

`std::nuf` exposes the NUF web framework's request and response values to
NXL programs. Both are ordinary maps, so they compose with the
`std.collections` operations and with a dynamic member read.

A request map is `{ method, path, query, headers, cookies, body }`:

| Function | Signature | Behaviour |
|---|---|---|
| `request(method, path)` | `(String, String) -> Value` | a fresh request with empty `query`, `headers`, `cookies` and `body` |
| `with_query(request, name, value)` | `(Value, String, String) -> Value` | a new request with the query parameter set |
| `with_body(request, body)` | `(Value, String) -> Value` | a new request with the body set |
| `with_cookie(request, name, value)` | `(Value, String, String) -> Value` | a new request with the cookie set |
| `query(request, name)` | `(Value, String) -> String` | the parameter, case-insensitively; missing is catchable (`NXL11012`) |
| `cookie(request, name)` | `(Value, String) -> String` | the cookie, case-insensitively; missing is catchable (`NXL11012`) |
| `json_body(request)` | `(Value) -> Value` | the body parsed as JSON; invalid is catchable (`NXL11006`) |

A response map is `{ status, body, headers }`, the same shape `std::http`
produces:

| Function | Signature | Behaviour |
|---|---|---|
| `response(status, body)` | `(Int, String) -> Value` | text/plain response |
| `json_response(status, value)` | `(Int, Value) -> Value` | compact JSON body with `Content-Type: application/json; charset=utf-8` |
| `error_response(status, message)` | `(Int, String) -> Value` | JSON `{"error": message}` body |
| `redirect(path)` | `(String) -> Value` | 302 with a `Location` header |
| `with_header(response, name, value)` | `(Value, String, String) -> Value` | a new response/request with the header set (case-insensitive replace) |
| `header(value, name)` | `(Value, String) -> String` | the header, case-insensitively; missing is catchable (`NXL11012`) |

```nxl
import std.json;
import std.nuf;

fn main() {
    let body = std.json.parse("{\"name\":\"ada\"}");
    let response = std.nuf.json_response(201, body);
    let answer = std.nuf.with_header(response, "X-Powered-By", "nexora");
    print(std.nuf.header(answer, "content-type"));  // application/json; charset=utf-8
}
```

### 16.4 Database values

`std::db` makes the NDB layer visible to NXL programs. It is **VM-only**:
blocking database I/O has no synchronous equivalent in Node or browsers, so
the JavaScript backend rejects these calls at compile time (`NXL2007`).
An NXL program opens the database its project configured in `nxl.toml`
(`[database] driver = ... path = ...`) and gets back an integer handle:

```nxl
import std.collections;
import std.db;

fn main() {
    let handle = std.db.open(".");
    std.db.execute(handle, "INSERT INTO learners (name, score) VALUES (?, ?);", "ada", 41);
    let rows = std.db.query(handle, "SELECT name, score FROM learners;");
    print(collections.length(rows));
}
```

| Function | Signature | Behaviour |
|---|---|---|
| `open(dir)` | `(String) -> Int` | opens the project's configured database; returns a handle |
| `query(handle, sql, ...params)` | `(Int, String, ...) -> Value` | runs a parameterized query; rows are a list of maps |
| `execute(handle, sql, ...params)` | `(Int, String, ...) -> Int` | runs a parameterized statement; affected-row count |
| `script(handle, sql)` | `(Int, String) -> Value` | runs a multi-statement DDL script |
| `close(handle)` | `(Int) -> Bool` | closes the handle; returns whether it was open |
| `sql_null()` | `() -> Value` | binds SQL `NULL` as an inline parameter |

SQL parameters are ordinary NXL values passed inline, like `print`'s
arguments: `Int`/`Float` bind as numbers, `Str` binds as text, `Bool` binds
as `1`/`0`, and `std.db.sql_null()` binds as SQL `NULL`. An inline parameter
list cannot be a homogeneous array literal, so parameters are variadic
rather than a list. Cell values are text: SQL `NULL` is the string `"NULL"`
and integers arrive as decimal strings — `std::strings::parse_int` and
`std::strings::parse_float` convert them. An unknown handle, a missing
`nxl.toml` or a driver failure is a catchable error (`NXL11019`).

## 17. Strings and Interpolation

```nxl fragment
let greeting = "Hello, ${user.name}!"
let raw = `C:\temp\path`
```

Interpolation is supported in regular string literals and can be used in templates and UI text output.

## 18. Operators

Implementation status: arithmetic, comparison, logical and
compound-assignment operators are parsed, lowered and executed on the VM and by
the JavaScript backend for their valid operand types. The bitwise and shift
operators are parsed but not lowered: they are refused during lowering with
`NXL2001` and a message that names the operator. The membership (`in`), type
test (`is`) and range (`..`) operators are parsed as well and are refused the
same way. The null-safe access operator is parsed but not lowered (`NXL2007`).

The full classification of every operator, with its evidence, is in
`specifications/language-conformance.md`.

### Arithmetic

```text
+ - * / %
```

### Comparison

```text
== != < <= > >=
```

### Logical

```text
and or not
```

### Bitwise

```text
& | ^ << >>
```

Parsed but not lowered: the language has no semantics for these operators,
and they are refused during lowering with `NXL2001` and a message that names
the operator ("operator '&' is not supported yet"). They are not a type
error: the operand types are fine, the operator has no meaning yet.

### Null-safe and Access

```text
?.
```

Parsed but not lowered (`NXL2007`); it has no semantics yet.

### Assignment

```text
= += -= *= /= %= ||= &&=
```

### Membership, Type Test and Range

```text
in is ..
```

Parsed but not lowered, like the bitwise operators: refused during lowering
with `NXL2001` and a message that names the operator.

## 19. Standard Semantics

### 19.1 Expression Model

NXL is expression-oriented, but statements are also valid where appropriate. Most control flow constructs return values.

### 19.2 Scope

Blocks create lexical scope. Variables are scoped to the nearest block, function, or module.

A name may not be redeclared: a `let`, a `const` or a loop binding that
reuses a name that is already in scope — in the same scope or in an enclosing
one — is rejected with `NXL2005`. NEXORA therefore has no shadowing: a name
means one binding for its whole lifetime, which keeps the identity of a
value unambiguous.

### 19.3 Evaluation Order

Evaluation in NXL is left-to-right for function arguments and index/field access chains unless overridden by specific runtime semantics.

### 19.4 Nullability and Optionals

Nullability is explicit in the type system. `Option<T>` and its alias
`Optional<T>` are recognized as annotations and resolve to one canonical
identity, including when nested (`Option<Array<Optional<Int>>>`). `Result<T, E>`
is likewise an annotation.

Not implemented: optional construction (there is no `Some`/`None`, `Ok`/`Err`
syntax or runtime value), null literals (`null` is parsed but not lowered),
optional pattern matching, and null-safe access.

A binding must be initialised, so an `Option<T>` is written as an annotation
on a value, not as an uninitialised binding:

```nxl fragment
let maybeName: Option<String> = loadName();
```

### 19.5 Static Type Checking

A program is checked before it runs: an invalid typed program is rejected by
the compiler, never executed. The rules are the same for every module, every
backend and every generic instantiation.

**Assignment compatibility.** A value may only be stored where its type fits:

- `let name: T = value` requires `value` to be a `T`.
- A later assignment to a binding must fit the type the binding was declared
  with — the written annotation when there is one, otherwise the type inferred
  from the initialiser.
- A field assignment (`s.field = value`) must fit the declared field type, at
  every depth (`s.inner.field = value`).
- An element assignment (`values[0] = value`) must fit the element type.
- A value of a generic type keeps its instantiation: `Box<Int>` and
  `Box<String>` are not interchangeable.

A mismatch is `NXL2001`.

**Call argument validation.** Every call whose target is known statically is
checked:

- The argument count must match the declared parameter count (`NXL2009`).
- Each argument must fit its parameter type (`NXL2001`).
- For a generic function or method the parameter types are substituted first,
  so the argument is checked against the instantiation, not against the erased
  declaration.
- A reference argument needs a reference parameter (`NXL2017`), and a mutable
  reference parameter needs a mutable borrow (`NXL2015`). A `&mut T` fits a
  `&T` parameter.

**Return type validation.** A returned value must fit the declared return
type of its function (`NXL2001`), and a function with a non-`Void` return type
must return a value on every path (`NXL2001`). The result of a method call and
of a call through a closure value keeps the declared result type of its
target, so the value can be checked where it is used.

**The dynamic boundary.** Some values have no static type. A value is dynamic
when the compiler cannot determine its type:

- a parameter without an annotation;
- a value produced by a call whose target is not known statically (a call
  through a function value that is not a closure literal, or a call on a
  receiver whose type is not known);
- a closure without a declared result type;
- a type parameter inside a generic body (see §12.3).

A dynamic value is compatible with every type: it is accepted wherever a
concrete type is expected, and it is never rejected for a type mismatch. This
is the only place where the type system is gradual.

A dynamic value never *replaces* a known type. Where the program declares a
type — a function's return type, a method's return type, a closure's declared
result type, a field's annotation, a parameter's annotation — the compiler
uses that type, so an invalid typed program cannot pass because an internal
type was turned into a dynamic one.

**Dispatch rules.** NEXORA has no overloading and no dispatch on argument
types: a name denotes one declaration. A duplicate function or method is
rejected (`NXL2005`). A method call on a receiver whose type is known but
which does not declare the method is a run-time error by design, because
method dispatch is dynamic; the *arguments* of a declared method are checked
statically.


## 20. Grammar Intent

The language uses a clean block-based syntax inspired by modern typed languages, but it remains intentionally distinct from them. It supports compact, readable expressions while retaining formal structure and strong typing.

## 21. Summary

NXL is a typed, modern, cross-platform language meant to unify application development across web, backend, database, async systems, UI, and interoperability boundaries. Its syntax is designed to be readable, productive, and extensible while preserving strong type and runtime semantics.

## 22. Compiler Frontend Conformance Status

This section is evidence-based. Each construct is labeled with one of:
Implemented, Partially implemented, Experimental, Parsed but not lowered,
Unsupported, or Not implemented. "Parsed" never implies type checking,
lowering, or runtime support.

- Lexing and parsing — Implemented for the documented forms, including
  declarations, modules/imports, types and generics, control flow, patterns,
  collections, closures, interpolation, and async/concurrency expressions.
- Lowering to NIR — Implemented for the executable subset described in
  `docs/04-language-reference.md`.
- Type checking — Partially implemented: primitive and composite types,
  generic substitution, reference/ownership rules, and `where` bounds are
  checked; there is no trait-object type, no full flow typing, and dynamic
  values remain gradual.
- NIR verification — Partially implemented: the verifier checks control-flow
  structure, value definitions, signatures, operand and result types for the
  instruction kinds the lowerer emits, and handler placement. It is not a
  proof of memory safety.
- Backends — VM implemented (authoritative); JavaScript implemented for the
  documented subset; Rust implemented for a small straight-line subset and
  refuses everything else with `NXL2007`.
- Diagnostics — Partially implemented: the compiler reports a single primary
  diagnostic per compilation with an optional help; it does not recover to
  report multiple independent errors in one run. Parse errors in *different
  files* are independent and are reported together.
- Diagnostic contract — Implemented: every diagnostic carries a stable code,
  a severity, a message, the file it was raised in with a 1-based line and
  column, an optional help and optional related locations. The human-readable
  form starts with the stable bare line (`error[CODE]: message`) and
  continues with the position and the source excerpt; the machine-readable
  form (`--json`) always carries every key. The catalogue of codes is in
  `docs/26-diagnostics.md`.
- Memory safety — Not claimed. The ownership checker reasons about lexical
  scopes and binding names; there is no alias analysis through aggregates,
  FFI, or concurrent shared state, and no lifetime inference or NLL.

The current Rust NXL frontend and its tested syntax are described in
`compiler/README.md` and `compiler/tests/language_frontend_tests.rs`.
Unsupported lowering is reported explicitly. The Python prototype remains an
independent reference implementation and is not a conformance oracle for syntax
or semantics that it does not implement.

### 22.1 Construct-by-construct conformance

`specifications/language-conformance.md` classifies every construct the
parser accepts: its AST form, whether it lowers, whether the VM runs it,
whether the JavaScript backend emits it, and its status — Implemented,
Partially implemented, Experimental, Parsed but not lowered, Unsupported or
Not implemented. The classification is locked by
`compiler/tests/module_3_1_a5_tests.rs`, so a change in behaviour without a
change in the matrix fails the conformance suite. The deferrals listed there
are deliberate: each one is refused with a named diagnostic rather than half
supported.

Open specification questions: empty `{}` is ambiguous between map and set (both
forms are parsed but not lowered, so this is not yet observable); single-quote
strings are ordinary strings, so the reserved `Char` type has no literal form;
and interpolation escaping/formatting semantics are not normatively defined.
