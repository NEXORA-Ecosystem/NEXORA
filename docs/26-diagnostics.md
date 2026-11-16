# Diagnostics reference

Module: 3.1 (A6) — Diagnostics and Error Reporting
Status: the diagnostic contract of the NEXORA compiler as implemented

Every diagnostic the compiler produces is a **code**, a **severity**, a
**message**, a **location** and, where it helps, a **help** and **notes**. The
codes are stable: a code keeps its meaning for the life of the product, so a
tooling integration can branch on it.

## The shape of a diagnostic

| Field | Meaning |
| --- | --- |
| `code` | The stable identifier, `NXL` followed by digits. |
| `severity` | `error`, `warning`, `note` or `hint`. Every diagnostic the compiler produces today is an `error`; the other levels exist so the shape never has to change when warnings start surfacing. |
| `message` | What went wrong, in one sentence, naming the construct. |
| `file`, `line`, `column` | The 1-based location. The file is the one the diagnostic was raised in — an error inside an imported module points at that module, not at the entry file. |
| `help` | What to do instead, when there is one obvious thing to do. |
| `notes` | Related locations: the declaration a suggestion means, the module a name lives in. |

## How a diagnostic is rendered

The human-readable form starts with the bare line — `error[CODE]: message` —
and continues with the location and the source excerpt:

```text
error[NXL2001]: field 'value' of 'Box<Int>' has type String, expected Int
  --> src/app/box.nxl:3:30
   |
 3 |     return Box<Int> { value: "text" };
   |                              ^^^^^^
```

The first line is a stable contract: it never changes for a given code and
message. The rest is the position and the excerpt, which follow the file the
diagnostic names.

## Machine-readable output

`nxlc check --json`, `nxlc run --json` and `nxlc build --json` print a JSON
array of diagnostics — `[]` when there is nothing to report. Every key is
always present; an unknown value is `null`, never a missing key, so a consumer
never has to probe for field existence.

```json
{
  "code": "NXL2004",
  "severity": "error",
  "message": "unknown type 'Imaginary'",
  "file": "src/main.nxl",
  "line": 2,
  "column": 1,
  "help": null,
  "notes": [],
  "rendered": "error[NXL2004]: unknown type 'Imaginary'\n  --> src/main.nxl:2:1\n..."
}
```

`notes` and `rendered` are additive: a consumer that ignores them still reads
the same contract. A diagnostic that carries further diagnostics contributes
all of them to the array.

## More than one diagnostic

The compiler reports one diagnostic per compilation for a *semantic* error,
because the rest of the project cannot be checked reliably once a file fails
to lower. Parse errors in *different files* are independent, so a project
check reports all of them at once: the first is the primary diagnostic and
the others follow it (in the human-readable output and in the JSON array).

Inside one file the parser still stops at the first syntax error.

## The code catalogue

### Lexical errors — `NXL0xxx`

| Code | Meaning |
| --- | --- |
| `NXL0001` | Unexpected character. |
| `NXL0002` | Numeric literal problem: a base prefix without digits, or a value outside the supported range. |
| `NXL0003` | Unsupported string escape. |
| `NXL0004` | Unterminated string literal. |
| `NXL0005` | Unterminated block comment. |
| `NXL0006` | Unterminated string interpolation. |
| `NXL0007` | A string interpolation without an expression. |

### Syntax errors — `NXL1001`

| Code | Meaning |
| --- | --- |
| `NXL1001` | The source does not match the grammar. The message says what was expected. |

### Semantic and type errors — `NXL2xxx`

| Code | Meaning |
| --- | --- |
| `NXL2001` | A type mismatch: an assignment, an argument, a return value, a field, an operator or a type argument that does not fit. |
| `NXL2002` | An undeclared name: a function, a type, a field, a module or an enum variant that does not exist. |
| `NXL2004` | An unknown type in an annotation. |
| `NXL2005` | A duplicate declaration: a function, a type, a method, a parameter or a binding that is declared twice. |
| `NXL2006` | A `Void` result bound to a name. |
| `NXL2007` | A construct that is parsed but not lowered, or one a backend cannot run. |
| `NXL2008` | An invalid assignment target, or an assignment to an immutable binding. |
| `NXL2009` | A wrong number of arguments in a call. |
| `NXL2010` | A `return` outside a function. |
| `NXL2011` | A `break` outside a loop. |
| `NXL2012` | A `continue` outside a loop. |
| `NXL2013` | An unreachable catch clause after a bare catch. |
| `NXL2014` | A generic constraint that cannot be satisfied or is not supported. |
| `NXL2015` | A borrow-rule violation: writing through an immutable reference, rebinding a reference, or a mutable reference parameter that received an immutable borrow. |
| `NXL2016` | A use of a value after it was moved. |
| `NXL2017` | A reference that cannot be tracked: passed where no reference is declared, stored in a field, returned, or escaping its borrow scope. |

### NIR verification errors — `NXL3xxx`

| Code | Meaning |
| --- | --- |
| `NXL3001` | The lowered module is missing its format or source metadata. |
| `NXL3002` | Two declarations hash to the same type identity. |
| `NXL3003` | A user type uses a name reserved for a primitive. |

### Runtime errors

| Code | Meaning |
| --- | --- |
| `NXL8001` | The JavaScript runtime could not write its temporary file. |
| `NXL8002` | The JavaScript runtime could not start Node.js. |
| `NXL8003` | The JavaScript program timed out or failed. |
| `NXL9001` | A runtime error in the VM (a failed assertion, an out-of-bounds index, a non-iterable value, a failed task). |

### Tooling and subsystem errors — `NXL1xxxx`

| Range | Meaning |
| --- | --- |
| `NXL10001`–`NXL10003` | Concurrency: a task that failed, a channel that is closed, a timeout. |
| `NXL11001`–`NXL11019` | The standard library and the C ABI: an unknown builtin, a wrong argument, an unsupported signature, a JSON parse failure (`NXL11006`), a map lookup for an absent key (`NXL11018`), or a database/driver failure (`NXL11019`). |
| `NXL12002`–`NXL12025` | The CLI and the project layout: a missing manifest, an unreadable file, an unknown build target. |
| `NXL13001`–`NXL13012` | The package manager: a missing package, a lockfile mismatch, a publish refusal. |

## What a tool can rely on

- A **code** keeps its meaning; a new code is added rather than an existing
  one redefined.
- The **first line** of the human-readable form is stable for a given code and
  message.
- The **JSON keys** are always present; `null` means "unknown", never
  "absent".
- The **location** names the file the diagnostic was raised in, with a 1-based
  line and column.
- The catalogue above is checked by
  `compiler/tests/module_3_1_a6_tests.rs`: a code that is not in it fails the
  conformance suite.
