# NIR Design Specification

## 1. Purpose

NIR (NEXORA Intermediate Representation) is the canonical type-checked representation of NXL source code. It is the bridge between the frontend language and the eventual execution backends.

## 2. Design Goals

- backend-agnostic representation
- typed program model
- optimization-ready structure
- cross-platform execution support
- explicit safety and memory semantics
- support for async and concurrency boundaries
- strong interoperability contracts with external runtimes

## 3. High-Level Structure

```text
Module
├── name
├── imports
├── exports
├── type_defs
├── functions
├── globals
├── metadata
└── entry_point
```

## 4. Core IR Entities

### Module
A Module contains all top-level declarations.

### Function
A Function contains:

- name
- signature
- return type
- local variables
- body blocks
- metadata

### Block
A Block contains instructions and control-flow edges.

### Instruction
Instructions represent operations such as:

- constants
- allocations
- arithmetic
- comparisons
- calls
- branches
- returns
- awaits
- sends/receives for channels and actors

## 5. Type Model in NIR

NIR must preserve the type semantics of NXL, including:

- primitive types
- arrays
- tuples
- maps
- enums
- structs
- references and borrowing markers
- generics
- optional and result types

## 6. Value Model

Values in NIR include:

- immediate scalar values
- heap-allocated objects
- references
- closures
- tasks or async handles
- channel endpoints
- foreign ABI handles

## 7. Control Flow Model

NIR uses a structured CFG representation, with explicit support for:

- branching
- loops
- function calls
- early returns
- exceptions and error paths

## 8. Safety and Memory Semantics

NIR should carry metadata for:

- ownership state
- borrow validity
- lifetime boundaries
- unsafe block markers
- resource cleanup requirements

This allows backend code generation and runtime tooling to enforce safe execution without losing portability.

## 9. Async and Concurrency Representation

NIR must explicitly model:

- task creation
- await points
- channel send and receive
- actor message dispatch
- cancellation and synchronization

## 10. ABI and Interop Representation

Foreign boundaries must be visible in NIR through explicit bridge declarations, including:

- function signatures
- memory layout requirements
- call conventions
- conversion layers
- error mapping rules

## 11. Target Backends

NIR is designed to target:

- NXL VM
- native machine code
- WASM
- web runtime
- desktop/mobile codegen
- embedded targets

This module defines the design only; actual backend implementation remains future work.

## 12. The verified IR contract

NIR is not a bag of instructions: every module the compiler produces is
verified before a backend sees it, and the verifier is the contract between
the front end and the back ends. The rules below are enforced by the
implementation, not by convention (Module 3.1, B1).

### 12.1 Every instruction is understood

The verifier's four views of an instruction - the values it defines, their
types, the values it uses, and its own type contract - are written as
exhaustive matches. Adding an instruction to the IR therefore **fails the
build** until the verifier says what the instruction defines, uses and
guarantees. An instruction can never be emitted by a compiler pass and be
silently ignored by the verifier.

### 12.2 Nested regions are part of the IR

`If`, `Loop` and `Try` carry nested instruction sequences. They are real NIR:
their instructions define and use values, so the verifier flattens them into
the enclosing block's execution order and checks them there. A value defined
inside a branch or a loop body is therefore visible to the verifier, and the
dominance rules apply to it.

The one exception is a loop's condition: it is produced by the loop's own
condition instructions, so it is defined *inside* the loop rather than
before it, and the verifier checks that the loop produces it.

### 12.3 What the verifier checks

- metadata: format version, source name, value metadata, debug spans;
- declarations: duplicate functions, signatures, types and foreign ABIs; the
  entry point; a function against its module signature;
- control flow: block identifiers, branch targets, reachability and
  dominance, and that a use is dominated by its definition;
- types: operand and result types, constant kinds, array and index
  contracts, struct and enum construction, iterator steps, handler and
  dispatch placement, and the return contract;
- references: cross-function calls against their signatures, foreign calls
  against their ABI, and calls that name nothing the module knows.

### 12.4 The dynamic boundary

Some values have no static type: an unannotated parameter, a value read out
of a dynamic structure, a call whose target cannot be resolved, and a type
parameter inside a generic body. The verifier accepts those wherever a
concrete type would be required, exactly as the type checker does. It never
*infers* a type for them, and it never rejects a program for the type of a
value it cannot know.

One boundary is deliberately left to the runtime: a method the receiver's
type does not declare is a catchable runtime error (`unknown method 'm' on
type 'T'`), not a static one. That is a language decision, and the verifier
does not change it.

### 12.5 How later language capabilities fit

The IR must be able to carry capabilities the language does not have yet.
The extension points are fixed here so that adding them does not disturb the
verified contract:

| Capability | How it is carried | What changes when it lands |
| --- | --- | --- |
| Collections (`append`, `length`, `map`, `filter`) | The existing `Array` value and the `ArrayNew`/`IndexGet`/`IndexSet` instructions, plus new instructions for the operations themselves | New instruction variants - and therefore verifier arms - plus the type of the element |
| Maps and dictionaries | The `Map` structural type already exists; a map value is a `Map` instance and a map literal is a new aggregate instruction | A new aggregate instruction and its field contract |
| JSON values and serialization | A JSON value is a map or tuple instance; a JSON document is a map | No new type: the existing structural types carry it |
| HTTP requests and responses | A request is a map of path, query, headers and body; a response is a map of status, headers and body | No new type; the web layer reads and writes maps |
| Database rows and results | A row is a map; a result set is an array of rows | No new type; the data layer materialises maps |

Two rules keep this honest. First, a capability that needs a *new value kind*
(a first-class JSON value, a request handle) must add it to the type model
and to the verifier together, never as an untyped hole. Second, the
structural types above are already in the IR's type model, so a future
capability that reuses them changes no verified contract - only the
instructions that produce and consume them.

## 13. Summary

NIR is the architectural backbone of the NEXORA platform. It ensures that
the language, runtime, and eventual code generators all reason about the
same type-safe, platform-neutral execution model.
