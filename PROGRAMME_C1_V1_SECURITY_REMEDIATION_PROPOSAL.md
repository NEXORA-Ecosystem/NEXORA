# Programme C1 V-1 Security Remediation Proposal

**Programme:** NEXORA Programme C | **Phase:** C1 follow-up (read-only planning)
**Repository:** `C:\xampp\htdocs\nxl` | **Branch:** `main` | **Baseline HEAD:** `fe5bfd1`
**Finding:** V-1 in `PROGRAMME_C1_POST_IMPLEMENTATION_SECURITY_VERIFICATION.md`
**Mode:** investigation only - no source, test or report was modified; no Git operation was performed.
**Priority:** **High** (owner instruction; evidence below supports it)
**Labels:** CONFIRMED / INFERRED / UNVERIFIED.

---

## 1. Executive summary

The C1 security policy (strict SSRF and project-root filesystem confinement for NUF handlers) is stored in thread-local variables. When NXL code executes `spawn`, the VM creates a **new OS thread** (`vm.rs:2712-2747`) and runs a child VM there. Thread-locals are not inherited, so code inside the spawned task runs under the default CLI policy with no filesystem root - even when the spawn happened inside a strict NUF handler. Nested spawns inherit the same weakened state.

The defect is in the *propagation boundary*, not the policy logic. The minimal correct fix is to snapshot the execution context at every thread-creation point and install it in the child thread (a scoped, save/restore guard - the pattern already used for the handler boundary). That requires changes in `vm.rs` (primary) and `concurrency.rs` (secondary), both outside the closed D5 scope, so a **scope extension is requested**.

## 2. Root cause analysis

### 2.1 Policy storage and lifetime

- `stdlib.rs:1217-1219`: `CURRENT_POLICY: Cell<ExecutionPolicy>` and `FS_ROOT: RefCell<Option<PathBuf>>` are `thread_local!`.
- `ExecutionContextGuard` (`stdlib.rs:1235`) saves the previous values and restores them in `Drop`.
- `resolve_fs_path` (`stdlib.rs:1306`) and `blocked_destination` (`stdlib.rs:1274`) read the thread-local state.

### 2.2 Boundaries

| Boundary | Code | Context propagation today |
|---|---|---|
| tokio worker → handler blocking task | `handler.rs:254-258` | Correct: guard installed **inside** the blocking closure |
| VM handler thread → NXL `spawn` thread | `vm.rs:2718` (`std::thread::Builder::new().spawn`) | **None** - child VM starts with defaults |
| Rust caller → `concurrency::spawn` thread | `concurrency.rs:151` | **None** - used by `TaskGroup` (`concurrency.rs:371`) |
| Nested spawn | same `vm.rs` opcode in the child VM | **None**, recursively |

The child VM is constructed with `Vm::with_output(program, output)` (`vm.rs:2727`) and immediately calls the target function; no context is captured or installed. A NUF handler that does `spawn work(untrusted_url)` therefore performs outbound HTTP or filesystem access under the CLI policy (loopback/private HTTP allowed, absolute filesystem paths allowed, no project-root confinement).

### 2.3 Async migration

The VM is synchronous: no `.await` exists inside the guarded region, so async task migration cannot split a guard from its work. The only inheritance failure is OS-thread creation. tokio worker threads never carry the policy, which is correct because the policy is installed only on the thread that executes VM code.

## 3. Confirmed behaviour versus inferred exploitability

- **CONFIRMED (code structure):** a new OS thread starts without `CURRENT_POLICY`/`FS_ROOT`; the guard is thread-local; `vm.rs` spawns raw threads.
- **CONFIRMED (mechanism, by existing tests):** thread-locals are per-thread; the C1 tests demonstrate policy restore on the installing thread.
- **INFERRED (not executed):** an actual handler exploiting this path. No exploit test was written or run (read-only assignment; also no handler fixture exists that spawns and then performs fs/http).
- **UNVERIFIED:** whether any real NEXORA application uses this pattern today; and whether the JS backend (which lacks these namespaces) is affected (it is not - the namespaces do not exist there).

## 4. Security impact

- Bypasses both FS-1 confinement and the strict SSRF policy for spawned NXL tasks inside a NUF handler.
- The handler author is trusted, but the *values* (URLs, paths) are request-derived; a handler that delegates work to a task with untrusted input loses the protection without any visible warning.
- Not remotely exploitable by itself: it requires handler code that spawns a task and passes untrusted values to it. This is why severity is High rather than Critical.
- CLI programs are unaffected in practice (they already run with the relaxed policy).

## 5. Remediation alternatives

| Criterion | A. Explicit propagation through execution APIs | B. Shared execution-context abstraction | C. Scoped propagation at async/blocking/OS-thread boundaries | D. Central policy service independent of thread-locals |
|---|---|---|---|---|
| Security correctness | High if every call site is updated | High (single value type) | High (boundaries are few and enumerable) | Medium alone: a global service cannot know which execution a new thread belongs to without propagation |
| Async compatibility | N/A (VM is sync) | Good | Good | Good, but context lookup per call adds contention |
| OS-thread compatibility | Requires signature changes everywhere | Good with C | Good - explicit install in child thread | Still needs inheritance logic (same as C) |
| Performance | Neutral | Neutral (Copy struct) | Low cost (one snapshot per spawn) | `Mutex` lookup on every stdlib call - measurable overhead |
| API compatibility | **Breaking** - stdlib/VM signatures change broadly | Additive | Additive | Additive but semantics change globally |
| Required source changes | vm.rs, stdlib.rs (all signatures), backends | stdlib.rs + vm.rs | stdlib.rs + vm.rs + concurrency.rs | stdlib.rs + vm.rs + global state |
| Regression risk | Very high | Medium | **Low** | Medium-high (isolation between concurrent handlers) |
| Testability | Hard (must touch everything) | Good | **Good** - can test each boundary | Good |
| Long-term maintainability | Excellent in theory, costly in practice | Good | Good | Poor (global mutable state) |

**A** would be the "purest" design but requires threading a context parameter through every stdlib entry and the VM dispatch - a broad public API redesign, exactly the kind of change the Programme C governance forbids without separate approval.

**D** alone does not solve inheritance: a global map keyed by thread id still has no entry for a newly created thread unless the spawn site copies it, and a process-wide policy would break concurrent handlers with different project roots (regression scenario 8).

## 6. Recommended architecture

**B + C: a small `ExecContext` value (policy + filesystem root) with scoped install/restore at every thread boundary.**

- `ExecContext` already exists implicitly as the pair held in the thread-locals; expose it as a `Copy`-able snapshot (`fn current_context() -> ExecContext`) and a guard that installs it (`ExecutionContextGuard::install(context)`).
- At each spawn site, capture the parent context and move it into the child closure, where the guard is installed before any VM/stdlib work and restored on drop.
- The NUF handler boundary keeps using the strict context; CLI keeps the default.

This is additive, testable per boundary, does not change the VM's public API, and preserves isolation between concurrent handlers (each execution carries its own context).

## 7. Exact proposed file changes (scope extension required)

The previous D5 scope is closed; none of the following is authorised yet.

| File | In D5? | Proposed change |
|---|---|---|
| `compiler/src/stdlib.rs` | Yes (already modified) | Add `ExecContext` snapshot type, `current_context()`, and `ExecutionContextGuard::install(ctx)`; keep existing thread-local storage as the per-thread mechanism |
| `compiler/src/vm.rs` | **No** | In `spawn_call` (`vm.rs:2712-2747`), capture the context before `std::thread::Builder::spawn`, move it into the child, install a guard around `Vm::with_output(...).call_function(...)` |
| `compiler/src/concurrency.rs` | **No** | In `spawn` (`concurrency.rs:145-159`), capture and install the same guard around `f()` |
| `compiler/tests/language_frontend_tests.rs` or a new test file | **No** (new test file) | Regression scenarios 3-9 (see section 8) |
| `compiler/tests/web_tests.rs` / `nuf_tests.rs` | Yes | NUF-level scenarios 1, 2, 10 |

**Scope extension requested:** authorisation to modify `compiler/src/vm.rs` and `compiler/src/concurrency.rs`, and to add tests in a new or existing approved test file. No change to `handler.rs`/`nuf.rs`/`web.rs` is expected beyond what C1 already did.

## 8. Regression test matrix

| # | Scenario | Proposed test location | Expected result |
|---|---|---|---|
| 1 | NUF handler filesystem confinement | `nuf.rs` in-module or `web_tests.rs` | handler in root can read project files, `../` refused |
| 2 | NUF handler strict SSRF policy | `stdlib.rs` in-module with guard | loopback/private refused in strict context |
| 3 | Spawned OS thread attempts fs outside project root | new integration test running an NXL program that spawns a task doing fs `../` | refused with the same policy error |
| 4 | Spawned OS thread attempts prohibited network destination | same, using `std::http` to a loopback address inside a strict context | refused |
| 5 | Nested spawned threads | spawn inside spawn | policy holds at depth 2 |
| 6 | Async task migration between worker threads | nuf timeout test (existing pattern) | policy correct before/after await (no policy use across await) |
| 7 | Blocking task execution | handler path test | guard installed on the blocking thread |
| 8 | Concurrent handlers with different contexts | two handlers, one root A one root B, in parallel | each sees only its own root |
| 9 | Restoration after task completion | blocking-pool thread reuse test (run strict then default) | default restored |
| 10 | CLI behaviour compatible with FS-1 | existing stdlib tests | absolute allowed, relative confined, `NXL_FS_STRICT` strict |

Scenarios 3-9 require an NXL fixture that spawns and uses fs/http; no external system is contacted (loopback only, or a local test server).

## 9. Compatibility impact

- CLI programs: no change (default context propagated unchanged).
- NUF handlers: spawned tasks become stricter - the intended security behaviour; handler code relying on the weaker behaviour in spawned threads would now receive policy errors.
- No public API removal; `ExecContext` and the guard are additive.
- Performance: one small struct copy per thread spawn; negligible.

## 10. Implementation phases

| Phase | Content | Exit criteria |
|---|---|---|
| V1-P1 | `ExecContext` snapshot/install in `stdlib.rs` + guard in `vm.rs::spawn_call` | Scenario 3/4/5 tests pass |
| V1-P2 | `concurrency::spawn` guard | Scenario 8/9 tests pass |
| V1-P3 | NUF-level scenarios 1/2/6/7/10 + documentation update | All scenarios pass; full workspace green; CI green |

## 11. Acceptance criteria

- AC-V1-1: a spawned task inside a strict handler performs fs/http under the strict policy and the handler root (tested).
- AC-V1-2: nested spawns keep the policy (tested).
- AC-V1-3: concurrent handlers with different roots stay isolated (tested).
- AC-V1-4: policy is restored after the task and after blocking-thread reuse (tested).
- AC-V1-5: CLI behaviour unchanged (existing tests pass).
- AC-V1-6: fmt, clippy, audit, release build, full workspace green; fresh three-platform CI green.
- AC-V1-7: no test weakened, skipped or retried.

## 12. Remaining risks

- Threads created outside the runtime (FFI libraries, external crates) cannot be controlled by this mechanism - documented.
- If a future async scheduler replaces OS threads, the propagation points must be revisited.
- TOCTOU and non-cancellable blocking work remain as documented C1 residuals.
- Fixing only `vm.rs` and not `concurrency.rs` (or vice versa) would leave the other path open; both are included.

## 13. Required owner decisions

| ID | Decision | Recommendation |
|---|---|---|
| V1-D1 | Approve V-1 remediation at all (High priority) | Yes |
| V1-D2 | Grant scope extension for `vm.rs`, `concurrency.rs`, and regression tests | Yes |
| V1-D3 | Accept the additive `ExecContext` API in `stdlib.rs` | Yes |
| V1-D4 | Confirm whether spawned tasks must inherit the **strict** context (recommended) or may opt out | Inherit strictly |
| V1-D5 | Authorise Phase V1-P1 only, or the full V1-P1..P3 sequence | P1-P3 with a phase gate |

No implementation will begin without approval. No Phase C2 work will begin.
