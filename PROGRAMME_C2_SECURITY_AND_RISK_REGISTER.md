# Programme C2 Security and Risk Register

**Programme:** NEXORA Programme C2 | **Baseline:** `b7cd56f` (`main`, clean) | **CI:** run `51411178335` attempt 3 green
**Mode:** assessment only - no risk below is claimed fixed.
**Evidence classes:** CONFIRMED (observed in source/tests/CI), STRONGLY INFERRED (follows from confirmed facts), POSSIBLE (plausible, not demonstrated), NOT VERIFIED.
**Severity:** Critical / High / Medium / Low / Informational.

---

## 1. Closed in Programme C1/V1 (not reopened)

These were remediated and accepted with documented exceptions. They are listed once for continuity and are **not** counted as open.

| Closed risk | Resolution | Residual note |
|---|---|---|
| Predictable session tokens (`DefaultHasher`) | CSPRNG 128-bit tokens (`nuf.rs`) | - |
| Sessions never expire / unbounded | 8 h absolute, 30 min idle, 10,000 cap, LRU, concurrency-safe | In-memory only (SR-C2-02) |
| No HTTP body limit / request timeout | 2 MB `DefaultBodyLimit`, 30 s timeout (configurable) | Timeout does not cancel work (SR-C2-04) |
| Handler path traversal / symlink escape | Canonicalized confinement + regression test | TOCTOU remains (SR-C2-06) |
| Unbounded handler cache | Bounded LRU (128) | - |
| Handler concurrency unbounded | Semaphore 2 x CPU, owned permits, 503 overload | - |
| VM stdlib SSRF (main path) | Connection-time address validation, strict/CLI policy, mapped IPv6 | FFI threads (SR-C2-05) |
| `std::fs` unconfined | FS-1 policy applied to all fs ops | Not yet callable from NXL in full (audit 6) |
| Execution context lost in spawned threads | `ExecContext` propagated in VM and `concurrency::spawn` (V1-P1..P3; CI green) | FFI-created threads |

## 2. Open risk register

| ID | Category | Risk | Severity | Evidence class | Basis |
|---|---|---|---|---|---|
| SR-C2-01 | AuthZ / isolation | `security::Capabilities` is implemented and tested but enforced nowhere; the VM has no sandbox mode | High | CONFIRMED | No call sites outside `security.rs` (grep) |
| SR-C2-02 | Session/auth state | Sessions and users are in-memory only; restart logs everyone out; no shared store for multiple processes | High | CONFIRMED | `nuf.rs` `SessionStore`/`AuthStore` |
| SR-C2-03 | Session security | The framework never emits the `nxl_session` cookie, so HttpOnly/Secure/SameSite are the application's responsibility | Medium | CONFIRMED | No `Set-Cookie` in `compiler/src` |
| SR-C2-04 | Blocking operations | A timed-out handler keeps executing and holding a permit until it finishes; no cancellation | Medium | CONFIRMED | `handler.rs:241-260` |
| SR-C2-05 | Thread/task isolation | Threads created by FFI or external libraries do not inherit the execution context | Medium | CONFIRMED mechanism; exploitation POSSIBLE | Thread-local propagation only at known spawn sites |
| SR-C2-06 | Filesystem confinement | TOCTOU: a symlink swapped between check and use can escape the confined root | Medium | CONFIRMED limitation | `confined_join` check-then-use |
| SR-C2-07 | Network client | `std::http` is plaintext HTTP only; no TLS | Medium | CONFIRMED | `stdlib.rs` TLS error |
| SR-C2-08 | NUF completeness | Only GET and POST are routed (no PUT/PATCH/DELETE) while the module header claims verbs are implemented | Medium | CONFIRMED | `web.rs:755-817`, `nuf.rs:709-718` |
| SR-C2-09 | Resource exhaustion | No rate limiting on the server (primitive exists, unwired) | Medium | CONFIRMED | `security::RateLimiter` no call sites |
| SR-C2-10 | Web | WebSocket upgrade handlers accept connections without authentication | Medium | POSSIBLE | `nuf.rs:952-969`; depends on deployment |
| SR-C2-11 | Database reliability | PostgreSQL/MySQL/MariaDB drivers have no live-server integration tests in CI; only SQLite is verified | High (reliability) | CONFIRMED absence | `ndb.rs` drivers vs `ci.yml` without services |
| SR-C2-12 | Supply chain | Package trust is SHA-256 integrity against a local directory registry; no signature or trust root; no live registry | Medium | CONFIRMED | `pkg.rs` |
| SR-C2-13 | Installer/update | Release artifacts are checksummed (SHA-256) but not signed; installer verifies the hash only | Medium | NOT VERIFIED (full install flow), CONFIRMED (no signing in `release.yml`) |
| SR-C2-14 | Secrets | Secrets live in environment variables / manifest; no secret store, rotation, or redaction guarantees beyond `security::redact` | Low | CONFIRMED | `stdlib::env`, `[database]` config |
| SR-C2-15 | Secrets | Database credentials may be written into `nxl.toml` in user projects | Low | POSSIBLE | Manifest schema |
| SR-C2-16 | Test reliability | Pre-existing flakes: web harness Windows close race, `http_tests` port reuse, NLS stdio empty response once | Low | CONFIRMED | Observed across CR.5-CR.9 runs |
| SR-C2-17 | SSRF policy | CLI programs may reach loopback/private ranges by design (link-local/metadata blocked); a malicious URL in a CLI program is not sandboxed | Low | CONFIRMED by design | `stdlib.rs` policy |
| SR-C2-18 | API docs | OpenAPI output is generated but its accuracy is unverified | Informational | NOT VERIFIED | No validation test |
| SR-C2-19 | Reproducibility | No reproducible-build verification; artifacts may differ between builds | Low | NOT VERIFIED | No config or check |
| SR-C2-20 | Dependencies | 230 crate dependencies; current audit is clean but transitive trust is inherent | Low | CONFIRMED current clean | `cargo audit` CI + local |
| SR-C2-21 | Backend parity | JS backend lacks several std namespaces (VM-only), so the same program behaves differently by target | Informational (declared) | CONFIRMED | `docs/platform-support.md` |
| SR-C2-22 | Mobile | Android APK build exists but on-device launch unverified; iOS absent | Low (platform availability) | CONFIRMED | `docs/platform-support.md:75`, `mobile.rs:34` |

## 3. Severity rationale (summary)

- **High:** SR-C2-01 (no sandbox), SR-C2-02 (state loss/scalability), SR-C2-11 (untested engines).
- **Medium:** SR-C2-03..SR-C2-10, SR-C2-12, SR-C2-13 - real gaps with preconditions or availability impact.
- No **Critical** open risk was found: the remote-adjacent issues from the pre-C1 state (predictable tokens, unbounded sessions, no body limit, path traversal) are closed.
- No risk is labelled exploitable unless the evidence supports it; most are CONFIRMED code facts with POSSIBLE impact.

## 4. Treatment mapping

| Risk | Treatment task | Phase |
|---|---|---|
| SR-C2-01 | C2-01-T4 capability enforcement design | 2 |
| SR-C2-02 | C2-02-T2 persistent sessions/users (needs WS-03 for live multi-engine tests) | 3 |
| SR-C2-03 | C2-02-T2 cookie emission/attributes | 3 |
| SR-C2-04 | C2-01-T5 cancellation design + tests | 2 |
| SR-C2-05 | C2-01-T8 boundary documentation (defer engine change) | deferred in C2 |
| SR-C2-06 | Deferred; documented residual (platform APIs) | out of C2 |
| SR-C2-07 | C2-01-T3 TLS (dependency addition requires approval) | 2 |
| SR-C2-08 | C2-02-T1 verbs | 3 |
| SR-C2-09 | C2-02-T3 rate limiting | 3 |
| SR-C2-10 | C2-02-T5 WebSocket auth | 3 |
| SR-C2-11 | C2-03-T1 live-server matrix | 4 |
| SR-C2-12 | C2-05-T2 registry design, C2-05-T4 signing | 5 |
| SR-C2-13 | C2-07-T2 release signing | 7 |
| SR-C2-14/15 | Documented; configuration policy in C2-03 | 4 |
| SR-C2-16 | C2-07-T4 CI reliability work, including flake triage | 7 |
| SR-C2-17 | Policy review in C2-01-T4 | 2 |
| SR-C2-18 | C2-02-T9 OpenAPI accuracy | 3 |
| SR-C2-19 | C2-07-T2 (reproducibility noted) | 7 |
| SR-C2-20 | Continuous `cargo audit` (already in CI) | ongoing |
| SR-C2-21 | C2-01-T2 parity matrix | 2 |
| SR-C2-22 | C2-06-T4/T6 | 6 |

## 5. Security review assumptions and limits

- Findings are based on source inspection, existing tests and public CI conclusions; per-test CI logs were not retrievable (no authenticated access).
- Attack scenarios were not executed against external systems. The two local adversarial suites (web handler policy and stdlib policy) remain the executable evidence.
- FFI and external-library threads are a boundary, not a proven exploit; classification stays POSSIBLE.
