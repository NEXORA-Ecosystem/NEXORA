# Programme C1 Implementation Report

**Programme:** NEXORA Programme C | **Phase:** C1 - Secure Runtime Foundation
**Repository:** `C:\xampp\htdocs\nxl` | **Branch:** `main` | **Baseline HEAD:** `fe5bfd1`
**Authority:** owner-approved D1-D5 and U1 (FS-1) - see `PROGRAMME_C1_OWNER_DECISION_AND_SCOPE_APPROVAL.md`
**Companion documents:** `PROGRAMME_C1_SECURITY_REMEDIATION_REPORT.md`, `PROGRAMME_C1_TEST_AND_VALIDATION_REPORT.md`, `PROGRAMME_C1_ACCEPTANCE_REPORT.md`
**Status vocabulary:** Implemented / Tested / Verified / Partially implemented / Environment blocked / Not implemented / Deferred.

---

## 1. Scope

Authorised tasks: C1-01 (CSPRNG session tokens), C1-02 (session lifecycle), C1-03 (wire `ssrf_check` and `safe_join`), C1-05 (body limits and timeout), C1-06 (bounded handler execution), C2-04 (adversarial integration tests).

Authorised source modules: `nuf.rs`, `web.rs`, `handler.rs`, `stdlib.rs`, `vm.rs`. Authorised test locations: `tests/web_tests.rs`, `tests/nuf_tests.rs`, in-module tests of the five modules.

**`vm.rs` was not modified**: bounded execution was achievable entirely in `handler.rs` (owned permits), so no step-budget or VM change was needed (D4 explicitly excludes an instruction budget).

## 2. Files changed

| File | Tasks | Change |
|---|---|---|
| `compiler/src/nuf.rs` | C1-01, C1-02, C1-05 | CSPRNG session tokens; TTL/idle/capacity-aware session store; configurable body limit and request timeout; router layers |
| `compiler/src/web.rs` | C1-06 | Bounded handler semaphore on `SiteContext`; concurrency helper; eviction policy untouched |
| `compiler/src/handler.rs` | C1-06, C1-03 | Permit acquisition with 503 overload; permit owned by the blocking task; handler-scoped execution policy guard |
| `compiler/src/stdlib.rs` | C1-03 | Execution policy and guard; connection-time destination validation; fs confinement per FS-1 |
| `compiler/tests/web_tests.rs` | C2-04 | Oversized body (413) and just-under-limit tests |
| `compiler/tests/nuf_tests.rs` | C2-04 | Request-timeout (504) integration test |

No other source or test file was modified. No dependency, lockfile or workflow change.

## 3. Task implementation

### C1-01 - CSPRNG session tokens
- **Defect:** `SessionStore::token` hashed `(pid, nanos)` with `DefaultHasher` - predictable and not a token generator.
- **Implementation:** `SessionStore::create` now draws `crate::security::generate_token(16)`, which is `rand::rng()` (OS-seeded ChaCha, 128-bit token hex-encoded to 32 chars), retaining the collision loop.
- **Rationale:** reuse the already-audited CSPRNG helper instead of adding a dependency.
- **Tests:** `session_tokens_are_random_hex_and_unique` (1,000 tokens, format and uniqueness), `session_tokens_are_not_derived_from_process_or_time`, `sessions_are_isolated_between_tokens`, `logout_destroys_the_session`.
- **Status:** Implemented, Tested (Windows), Verified at unit level. Cross-platform verification pending CI (family-wide).

### C1-02 - Session lifecycle
- **Implementation (D1):** `Session { values, created, last_seen }`; absolute TTL 8 h, idle 30 min, capacity 10,000 by default; `with_policy` for tests. Every `get`/`set` re-checks both deadlines under the mutex, drops expired records and never treats them as valid. `create` purges expired records first, then evicts the least recently used session at capacity. Cleanup runs under the same mutex as all access.
- **Behaviour at capacity (predictable):** purge expired → evict LRU → insert. Documented on the method.
- **Cookie flags:** no `Set-Cookie` is emitted anywhere in `compiler/src` (verified by grep); the framework reads `nxl_session` but the application writes the cookie, so `HttpOnly`/`Secure`/`SameSite` remain the application's responsibility. **Deferred** to a later NUF phase (would be new framework functionality).
- **Persistence:** not introduced (outside scope). Sessions and users remain in-memory; documented limitation.
- **Tests:** idle expiry with record removal, absolute TTL despite activity, LRU at capacity, concurrent creation never exceeding capacity, isolation, logout.
- **Status:** Implemented, Tested (Windows). Cookie attributes Deferred; persistence Deferred.

### C1-03 - Wire `ssrf_check` and `safe_join`
- **SSRF:** in `stdlib::http::request`, the host-level `security::ssrf_check` runs in strict contexts; every resolved address is validated at connection time and only validated addresses are connected to (single resolution - no rebinding window between check and connect). Same filter applied to `std::networking::tcp_probe`. IPv4-mapped IPv6 is judged as its IPv4 address.
- **Policy (D2):** NUF handlers Strict (blocks loopback, private, link-local, metadata, unspecified, multicast, CGNAT); CLI relaxed (loopback/private allowed, link-local/metadata/unspecified/broadcast/multicast blocked).
- **Redirects:** `std::http` does not follow redirects (verified in source - it returns the 3xx response as-is), so a redirect cannot reach a prohibited destination; if redirect following is ever added it must revalidate each target.
- **DNS rebinding:** documented residual - resolution happens once per request and the validated `SocketAddr` is the one connected to; a later retry re-resolves.
- **Filesystem (FS-1/U1):** `resolve_fs_path` applied to every `std::fs` operation (`read_to_string`, `write_string`, `append_string`, `exists`, `is_file`, `is_dir`, `create_dir`, `remove_file`, `list_dir`, `file_size`). NUF handlers: absolute paths refused, relative confined to the project root. CLI: absolute unchanged; relative confined to the working directory; `NXL_FS_STRICT=1` opts into refusing absolute paths. Confinement is lexical (`security::safe_join`) plus canonicalisation of the deepest existing ancestor, defeating symlinked parents/files.
- **Residual risk:** symlink replacement between check and use (TOCTOU) is documented; a fully race-free guarantee needs platform-specific `openat`/`O_NOFOLLOW` APIs.
- **Tests:** address-policy unit tests (strict, relaxed, mapped IPv6), CLI confinement, handler-root confinement, symlink escape, removal/creation refusal.
- **Status:** Implemented, Tested (Windows). SSRF Verified at unit level; end-to-end strict-mode integration test through a real NUF handler is **Deferred** (the guard wiring is verified by construction and the policy by unit tests).

### C1-05 - Request body limit and timeout
- **Implementation (D3):** `WebConfig` gains `max_body_bytes` (default 2 MB, `[web] max_body_bytes`) and `request_timeout` (default 30 s, `[web] request_timeout_secs`), validated at startup. `App::into_router_with_limits` layers `DefaultBodyLimit` (413 before buffering) and a `tokio::time::timeout` middleware (504). `serve_async_until` passes the configured values.
- **Compatibility:** `into_router()` keeps the defaults, so existing callers are unchanged.
- **Timeout semantics:** the 504 bounds the response, not the work; a blocking VM task already running is not cancelled (documented in source and in the security report). The handler's own 30 s timeout remains.
- **Tests:** oversized body → 413, ~1 MB body → route still answers 200, slow route → 504 within the deadline (nuf tests).
- **Status:** Implemented, Tested (Windows). Cancellation of blocking work: **Not implemented** (explicitly out of D4 scope).

### C1-06 - Bounded handler execution
- **Implementation (D4):** `SiteContext` owns `handler_slots: Arc<Semaphore>` with `2 * available_parallelism` permits. `handler::respond` uses `try_acquire_owned`; saturation answers **503 Service Unavailable** immediately (predictable overload, no unbounded queue). The permit is moved into the `spawn_blocking` closure, so capacity is released only when the VM genuinely finishes - a timed-out response does not free a slot while work continues.
- **Tests:** `handler_slots_bound_concurrent_execution` (capacity, overload rejection, release) in `web.rs`.
- **Status:** Implemented, Tested (mechanism). End-to-end overload test through full handler execution: **Deferred** (requires many real handler VMs; documented).

### C2-04 - Adversarial integration tests
- `web_tests.rs`: oversized body rejected with 413; a body just under the limit still reaches the route.
- `nuf_tests.rs`: request timeout answers 504 without waiting for the handler.
- In-module: session lifecycle/isolation/logout, semaphore and handler-slot bounds, SSRF address policy, fs confinement/symlink.
- **Status:** Implemented for the above; no test was weakened, skipped or retried.

## 4. Compatibility notes

- `WebConfig` gained fields with defaults - struct literals using `..Default::default()` are unaffected.
- `SessionStore::create` keeps its signature; capacity eviction is the documented behaviour at capacity.
- CLI relative fs paths are now resolved to canonical-rooted absolute paths internally (same files, longer error paths). Absolute paths unchanged.
- Handler programs that used absolute filesystem paths or loopback/private outbound HTTP now receive policy errors - the intended C1 behaviour; NUF pages themselves are unaffected.
- No public API was removed.

## 5. Deferred / not implemented

| Item | Reason |
|---|---|
| Persistent sessions/users | Outside approved scope (C2-02) |
| Session cookie attribute emission | Framework never writes the cookie; new functionality |
| Cancellation of blocking VM work | D4 excludes step budgets; documented limitation |
| End-to-end strict-mode SSRF test through a handler | Time/complexity; unit coverage provided |
| End-to-end overload test | Requires many real handler VMs |
| macOS/Linux local execution | Environment blocked; CI is the cross-platform evidence |
| Fresh CI run (AC-15) | Requires owner push |

## 6. Report index

- `PROGRAMME_C1_SECURITY_REMEDIATION_REPORT.md` - policy, threats, residual risks.
- `PROGRAMME_C1_TEST_AND_VALIDATION_REPORT.md` - exact commands, counts, environment.
- `PROGRAMME_C1_ACCEPTANCE_REPORT.md` - AC-01..AC-15 status.
