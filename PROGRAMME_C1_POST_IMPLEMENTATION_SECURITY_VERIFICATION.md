# Programme C1 Post-Implementation Security Verification

**Programme:** NEXORA Programme C | **Phase:** C1 verification (read-only)
**Repository:** `C:\xampp\htdocs\nxl` | **Branch:** `main` | **Baseline HEAD:** `fe5bfd1`
**Scope:** verification only - no source, test or report was modified; no Git operation was performed.
**Labels:** CONFIRMED / INFERRED / UNVERIFIED / NOT APPLICABLE.

---

## 1. Repository and baseline verification

| Item | Result | Label |
|---|---|---|
| Path / branch | `C:\xampp\htdocs\nxl`, `main` | CONFIRMED |
| HEAD | `fe5bfd1bf729355328f381b7825aeb88fb530db0` | CONFIRMED |
| Working tree | C1 changes uncommitted: 4 source files, 2 test files; 4 CR reports modified (earlier work, preserved); Programme C documents untracked | CONFIRMED |
| Git operations in this assignment | None (read-only `status`, `diff`, `rev-parse`, `show`) | CONFIRMED |
| CI evidence | Last green run `51188526469` was for `fe5bfd1`, **which does not contain the C1 changes** | CONFIRMED |

## 2. Scope compliance (D5)

`git diff --name-only` lists exactly: `compiler/src/handler.rs`, `compiler/src/nuf.rs`, `compiler/src/stdlib.rs`, `compiler/src/web.rs`, `compiler/tests/nuf_tests.rs`, `compiler/tests/web_tests.rs` (plus the pre-existing report modifications).

- `compiler/src/vm.rs`: **not modified** (CONFIRMED - absent from the diff).
- No dependency, lockfile or workflow change (CONFIRMED).
- No other source or test file changed (CONFIRMED).
- **Out-of-scope modifications: none.**

## 3. Security review findings

### A. Filesystem policy and asynchronous execution

| Question | Finding | Label |
|---|---|---|
| Can async execution migrate between worker threads? | The VM is synchronous. The policy guard is created **inside** the `spawn_blocking` closure (`handler.rs:254-258`), so it lives on the one blocking thread that executes the handler; no `.await` occurs inside the guarded region. Thread migration therefore cannot split a guard from its work. | CONFIRMED |
| Is policy state correct across `.await` boundaries? | Not applicable inside the guarded region (synchronous VM). The surrounding async code never reads the policy. | CONFIRMED |
| Do blocking tasks inherit the intended policy? | Yes for the handler path: the guard is installed on the blocking thread itself, not on the tokio worker. This is the correct design (a guard installed outside would not propagate). | CONFIRMED |
| Can an fs operation execute without the expected confinement? | **Yes, in NXL-spawned OS threads.** `concurrency::spawn` creates a new OS thread (`concurrency.rs:144-159`); thread-locals are not inherited, so NXL code running in a spawned task inside a handler sees the default CLI policy and no handler fs root. The same applies to the SSRF policy. This is a real limitation of the thread-local approach. | CONFIRMED gap (exploit path INFERRED) |
| Do nested guards restore previous state? | The guard saves and restores both policy and root in `Drop` (`stdlib.rs:1235` region); restoration after a guard block is asserted by the handler-confinement test. Nested guards are correct by code inspection but have no dedicated test. | CONFIRMED by code; nesting UNVERIFIED by test |

Additional escape hatches (by design, outside the `std::fs` API): `std::process` can run arbitrary programs, `std::db::open(dir)` opens the database named by `dir/nxl.toml` (`stdlib.rs:2498`), and FFI/C-ABI code is unconfined. A complete sandbox is therefore **not** claimed.

### B. Filesystem confinement (FS-1)

| Rule | Finding | Label |
|---|---|---|
| NUF handlers confined to the project root | `ExecutionContextGuard::for_handler` sets `FS_ROOT`; `resolve_fs_path` (`stdlib.rs:1306`) refuses absolute paths and confines relative paths; all 10 `std::fs` operations call it | CONFIRMED |
| CLI relative paths confined to cwd | `confined_join(current_dir, ...)` (`stdlib.rs:1337`); unit test passes | CONFIRMED |
| CLI absolute paths unchanged | Returned as-is unless strict mode; unit test asserts equality with the input path | CONFIRMED |
| `NXL_FS_STRICT=1` strict mode | `strict_cli_mode()` (`stdlib.rs:1330`) refuses absolute paths when set | CONFIRMED by code; enabled-mode UNVERIFIED by test |
| Symlink traversal | Deepest existing ancestor canonicalized and required to stay under the root; symlinked file and symlinked parent directory both rejected; unit test creates a link where the OS permits (skipped on Windows without the privilege) | CONFIRMED where permitted |

Ordinary traversal (lexical `..`, absolute, root components) is protected by `security::safe_join` plus canonicalisation. **TOCTOU race protection is NOT provided**: a symlink replaced between the check and the filesystem call can still escape. A race-free solution needs `openat`/`O_NOFOLLOW`-style platform APIs. The documentation states this and does not claim otherwise (CONFIRMED limitation).

### C. SSRF protection

| Requirement | Finding | Label |
|---|---|---|
| DNS resolution and IP validation | Resolve once, then validate every address (`stdlib.rs:1862-1875`) | CONFIRMED |
| Connection destination binding | `TcpStream::connect_timeout(address, ...)` over the filtered `SocketAddr` list (`stdlib.rs:1884-1892`) - the validated address is the connected one | CONFIRMED |
| Second DNS resolution between validation and connection? | **No** in `std::http::request` or `std::networking::tcp_probe`; both connect to pre-resolved addresses | CONFIRMED |
| IPv4-mapped IPv6 | `blocked_destination` unwraps `::ffff:x` to IPv4 (`stdlib.rs:1274` region); unit-tested for loopback and metadata | CONFIRMED |
| Loopback/private policy | Strict (handler): blocked. CLI: allowed | CONFIRMED + tested |
| Link-local / metadata | Blocked in both policies; metadata hostnames also rejected in strict mode via `security::ssrf_check` | CONFIRMED + tested |
| Strict handler behaviour | Guard installed per handler invocation (see A) | CONFIRMED on the handler thread; bypass via spawned threads (A) |
| Relaxed CLI behaviour | Default policy; loopback/private allowed, tested | CONFIRMED |
| Redirect behaviour | `std::http` does not follow redirects - the 3xx response is returned as-is; no `Location` handling exists. `nuf::redirect` only constructs responses | CONFIRMED by inspection |
| DNS-rebinding protection | Within one request: yes (single resolution, validated connect). Across separate requests/retries: **no** - a later request re-resolves. | CONFIRMED partial; not over-claimed |

### D. Session security

| Requirement | Finding | Label |
|---|---|---|
| CSPRNG generation | `security::generate_token(16)` -> `rand::rng()` (OS-seeded) | CONFIRMED |
| Entropy/encoding | 16 bytes = 128 bits, 32 lowercase hex chars | CONFIRMED + tested |
| Absolute expiration | 8 h from `created` (D1), checked on every get/set | CONFIRMED + tested |
| Idle expiration | 30 min from `last_seen`, refreshed on access | CONFIRMED + tested |
| Capacity limit | 10,000; purge expired then evict LRU | CONFIRMED + tested |
| Concurrent access | Single mutex for all operations; 8-thread test never exceeds capacity | CONFIRMED + tested (mechanism) |
| Expired session rejection | `get`/`set` remove the record and return nothing | CONFIRMED + tested |
| Cleanup / LRU eviction | Opportunistic purge on create/access | CONFIRMED |

Can eviction/cleanup invalidate an active session unexpectedly? **Yes**: at capacity, a valid but least-recently-used session is evicted. This is the documented, predictable bound behaviour; the user is effectively logged out. Cleanup itself never removes a non-expired session. Expired records that are never touched can linger in memory, but they cannot authenticate and total memory is bounded by capacity (CONFIRMED).

### E. Bounded execution

| Requirement | Finding | Label |
|---|---|---|
| Semaphore limit | `2 * available_parallelism` (min 1 permit) (`web.rs:598-604`) | CONFIRMED + tested |
| Permit ownership | `try_acquire_owned` permit moved into the `spawn_blocking` closure (`handler.rs:242-255`) | CONFIRMED |
| Permit release | At closure end, i.e. after the VM actually finishes - not when the HTTP future completes | CONFIRMED by code |
| Timeout behaviour | 504 returned after 30 s; the blocking task is detached and keeps running | CONFIRMED |
| Overload response | Immediate `503 Service Unavailable`, no queueing | CONFIRMED + tested (mechanism) |
| Client disconnect | The axum future is dropped, but the blocking task continues to completion while holding its permit; detached tasks are bounded by the permit count, so they cannot accumulate without bound | CONFIRMED by code (behaviour test UNVERIFIED) |

The HTTP request timeout is explicitly **not** VM cancellation; this is documented and not over-claimed (CONFIRMED).

## 4. Test coverage assessment

Workspace totals verified from `c1f_workspace.log`: **53 targets, 1,349 passed, 0 failed, 0 ignored** (baseline was 1,332; +17).

| Area | New tests | Evidence quality |
|---|---|---|
| Session lifecycle | 8 (random/unique tokens, no pid/time derivation, isolation, logout, idle expiry, absolute TTL, LRU, concurrency) | Strong |
| SSRF address policy | 3 (strict classes, CLI classes, mapped IPv6) | Strong at unit level |
| FS confinement | 2 (CLI confinement/absolute unchanged; handler root, traversal, absolute refusal, ops refusal, symlink where permitted) | Good; symlink conditional on OS |
| Handler slots | 1 (capacity, overload rejection, release) | Mechanism only |
| Body limit | 2 (413 oversized, under-limit reaches route) | Strong |
| Request timeout | 1 (504 without waiting for handler) | Strong |

Coverage gaps (CONFIRMED): no end-to-end strict-mode SSRF test through a real NUF handler; no end-to-end overload test; no test that a spawned NXL thread loses the strict policy; no nested-guard test; `NXL_FS_STRICT=1` enabled-mode not tested.

## 5. Evidence and source references

- Session store: `compiler/src/nuf.rs:358-451`.
- Policy/guard: `compiler/src/stdlib.rs:1217-1260`; address policy `stdlib.rs:1274`; fs resolution `stdlib.rs:1306-1355`.
- HTTP enforcement: `compiler/src/stdlib.rs:1848-1902`.
- Handler permit and guard: `compiler/src/handler.rs:238-260`.
- Semaphore: `compiler/src/web.rs:594-610`, test `web.rs:1061`.
- Router limits: `compiler/src/nuf.rs:1070-1084`, timeout middleware `nuf.rs:1177`.
- VM thread spawn: `compiler/src/concurrency.rs:144-159`.
- Test logs: `C:\Users\mirro\AppData\Local\Temp\opencode\c1\` (`c1_lib.log`, `c1_web.log`, `c1_nuf.log`, `c1f_workspace.log`, `c1f_release.log`, `c1v_clippy2.log`, `c1v_fmt_check2.log`, `c1v_audit.log`).

## 6. Confirmed defects

No defect was found in the implemented code paths: tokens are CSPRNG, expiry/capacity are enforced, body/timeout limits work, permits are correctly owned, and the SSRF/FS checks apply to the operations they cover.

One **confirmed limitation with an inferred exploit path**:

- **V-1 - policy does not propagate to NXL-spawned OS threads.** `concurrency::spawn` starts a fresh OS thread (`concurrency.rs:144-159`); thread-locals (`CURRENT_POLICY`, `FS_ROOT`) are not inherited. An NXL handler that spawns a task and performs fs/http work inside it runs under the CLI policy with no project-root confinement. Code-level behaviour is CONFIRMED; whether any real application does this is UNVERIFIED. Not fixed in this assignment (read-only).

## 7. Residual risks

1. V-1 thread-local policy bypass (above).
2. TOCTOU symlink race in fs confinement.
3. Blocking VM work is not cancelled on timeout; timed-out work keeps a permit and CPU until it ends.
4. `std::process`, `std::db::open`, FFI and C-ABI remain unconfined by design.
5. No persistence: sessions/users are lost on restart; cookie attributes are not emitted by the framework.
6. No rate limiting; the body limit and handler cap reduce but do not remove DoS exposure.
7. No TLS in `std::http`; plaintext only.
8. Capability model (`security::Capabilities`) still unenforced.
9. macOS/Linux behaviour is not locally verified.

## 8. Acceptance status AC-01 to AC-15

| ID | Criterion | Status | Note |
|---|---|---|---|
| AC-01 | CSPRNG session tokens | PASS (local) | verified source + tests |
| AC-02 | Session expiry/invalidation | PASS (local) | |
| AC-03 | Capacity and cleanup bounded | PASS (local) | |
| AC-04 | SSRF enforced on outbound requests | PASS (local, VM stdlib) | exception V-1 for spawned threads |
| AC-05 | Redirect/DNS bypasses addressed | PASS (inspection) | redirects not followed; cross-request rebinding residual |
| AC-06 | FS checks protect operations | PASS (local) | exception V-1; TOCTOU residual |
| AC-07 | Traversal/symlink rejected | PASS (local) | symlink test conditional |
| AC-08 | Body limits enforced | PASS (local) | |
| AC-09 | Request timeout enforced | PASS (local) | |
| AC-10 | Blocking limits documented/addressed | PASS | no cancellation claimed |
| AC-11 | Handler concurrency bounded | PASS (local, mechanism) | |
| AC-12 | Existing functionality intact | PASS (local) | 1,349/0 |
| AC-13 | Focused + workspace tests pass | PASS (local) | |
| AC-14 | fmt, clippy, audit, release | PASS (local) | |
| AC-15 | Fresh 3-OS CI on C1 changes | **NOT VERIFIED** | no run exists for this code; requires owner push |

Report consistency checked: the five C1 documents agree on 1,349 tests, AC-15 NOT VERIFIED, and the deferred items. The old green run `51188526469` is correctly not presented as C1 validation.

## 9. Overall recommendation

**ACCEPT WITH DOCUMENTED EXCEPTIONS.**

Rationale: the approved C1 scope is implemented as designed, all local gates pass with exact counts, and no defect was found in the covered paths. Acceptance should be conditioned on: (1) AC-15 remaining open until a fresh three-platform CI run validates the C1 commit; (2) V-1 (thread-local policy not inherited by spawned NXL threads) being recorded as a known limitation and scheduled (candidate C1-12 or C2 hardening); (3) the documented residuals (TOCTOU, non-cancellable blocking work, in-memory sessions, unconfined process/db/FFI) carried in the risk register.

Owner approval is required before publication, committing, or any further implementation. No Phase C2 work has begun.
