# Programme C1 Security Remediation Report

**Programme:** NEXORA Programme C | **Phase:** C1
**Repository:** `C:\xampp\htdocs\nxl` | **Branch:** `main` | **Baseline HEAD:** `fe5bfd1`
**Authority:** D1-D5 and U1 (FS-1), `PROGRAMME_C1_OWNER_DECISION_AND_SCOPE_APPROVAL.md`
**Labels:** VERIFIED / TESTED / PARTIAL / BLOCKED / DEFERRED.

---

## 1. Summary

| Risk | Description | Before | After C1 |
|---|---|---|---|
| R-06 | Predictable session tokens (`DefaultHasher` of pid+nanos) | Open (Critical) | **Remediated** - OS-backed CSPRNG, 128-bit |
| R-07 | Sessions never expire, unbounded | Open (High) | **Remediated** - 8 h absolute, 30 min idle, 10,000 cap, concurrency-safe purge |
| R-04 | No explicit HTTP body limit | Open (High) | **Remediated** - 2 MB `DefaultBodyLimit`, configurable |
| R-16 | No request timeout for non-handler routes | Open (Medium) | **Remediated** - 30 s middleware, configurable |
| R-09 | Security primitives unenforced | Open (High) | **Partially remediated** - SSRF/path checks now enforced in VM stdlib; capability model still unwired (C1-04, out of scope) |
| R-10 | `std::http` SSRF | Open (High) | **Remediated** for VM stdlib (address-level validation) |
| R-11 | `std::fs` unconfined | Open (Medium) | **Remediated** per FS-1 (VM stdlib) |
| R-03 | Handler timeout does not stop work | Partial | **Partially remediated** - bounded concurrency + owned permits; cancellation still impossible (documented) |
| R-18 | Other tests may share the temp-race pattern | Open (Low) | Unchanged - not part of this phase's tests |
| R-14 | No rate limiting | Partial | Unchanged (C2-03) |
| R-13 | GET/POST only | Open | Unchanged (C2-01) |

## 2. Session security (C1-01, C1-02)

- **Entropy source (VERIFIED):** `security::generate_token(16)` → `secure_bytes` → `rand::rng()` (OS-seeded CSPRNG) → hex. 128-bit tokens, 32 hex characters.
- **No derivation from process/time (TESTED):** tokens cannot be reconstructed from pid or wall clock; the old scheme produced a single 64-bit hash (16 hex chars) and is gone.
- **Lifecycle (TESTED):**
  - Absolute TTL (8 h) and idle timeout (30 min) are enforced on every `get`/`set`.
  - Expired records are removed, not merely hidden: a later lookup re-checks and drops them.
  - Capacity (10,000) is never exceeded; eviction order is LRU after purging expired entries.
  - All mutation and cleanup happen under one mutex - no lock-free race.
- **Invalidation:** `destroy` (logout) removes the record; `flush` clears all.
- **Isolation:** values are namespaced by token; one session cannot read another's keys.
- **Residual limitations:**
  - In-memory only: a restart logs everyone out (acceptable now; persistence is C2-02).
  - The session cookie is written by the application, not the framework, so `HttpOnly`/`Secure`/`SameSite` are not enforceable here (DEFERRED).
  - Session lookup is a hash-map lookup; token comparison is not constant-time, but the tokens are high-entropy secrets and the map is keyed by exact token (no practical timing oracle).
  - Fixed-window tests use short sleeps; they are deterministic by wide margins but remain timing-based (standard practice).

## 3. Outbound network policy (C1-03 SSRF)

### 3.1 Policy by context

| Address class | NUF handler (Strict) | CLI program (relaxed) |
|---|---|---|
| Loopback (127/8, ::1) | blocked | allowed (local development) |
| Private IPv4 (10/8, 172.16/12, 192.168/16), CGNAT 100.64/10 | blocked | allowed |
| Unique-local IPv6 (fc00::/7) | blocked | allowed |
| Link-local (169.254/16, fe80::/10) incl. cloud metadata | blocked | **blocked** |
| Unspecified (0.0.0.0, ::), 0/8 | blocked | **blocked** |
| Broadcast / multicast | blocked | **blocked** |
| Public addresses | allowed | allowed |

`security::ssrf_check` additionally rejects known metadata hostnames and `localhost` in Strict mode.

### 3.2 Enforcement properties

- **Connection-time validation (TESTED):** addresses are resolved once, filtered, and only surviving `SocketAddr`s are used for `connect_timeout`; no second resolution can redirect the connection.
- **IPv4-mapped IPv6 (TESTED):** `::ffff:127.0.0.1` and `::ffff:169.254.169.254` are judged as their IPv4 counterparts, so they cannot bypass a block.
- **Redirects (VERIFIED by inspection):** `std::http` does not follow redirects; it returns the 3xx response. No redirect-based SSRF exists today, and any future redirect support must revalidate each hop.
- **Residual DNS risk (documented):** per-request validation cannot protect a caller that retries later against an attacker-controlled DNS answer; rebinding between the single resolution and the connect is eliminated, rebinding across separate requests is not.
- **Scope of enforcement:** the policy lives in the VM standard library. The JavaScript backend does not implement `std::http`/`std::fs`/`std::networking` (verified: no such names in `backend.rs`), so there is no unguarded second implementation. FFI/C-ABI calls can still reach the network/disk directly - that is an explicit escape hatch of the language, outside C1.

### 3.3 Compatibility

Loopback and private HTTP remain usable from CLI programs, so local development and existing tests keep working. NUF handlers that contacted loopback/private services will now be refused - an intended security change, to be documented for users.

## 4. Filesystem confinement (C1-03 FS)

### 4.1 FS-1 rules (owner-approved)

1. NUF handlers: confined to the project root (absolute paths refused).
2. CLI: relative paths confined to the working directory.
3. CLI: absolute paths unchanged.
4. `NXL_FS_STRICT=1` opts the CLI into refusing absolute paths.

### 4.2 Enforcement

- Every `std::fs` operation goes through `resolve_fs_path` (VERIFIED: read, write, append, exists, is_file, is_dir, create_dir, remove_file, list_dir, file_size).
- Lexical rejection uses `security::safe_join` (absolute, `..`, root components).
- Symlink escape is rejected by canonicalizing the deepest existing ancestor and requiring it to remain under the canonical root; this covers symlinked files, symlinked parent directories and non-existent targets under a symlinked directory (TESTED where the OS allows symlink creation; on Windows the test skips without privileges, matching the existing `web.rs` pattern).
- Errors name the user-supplied path, not the resolved host path.

### 4.3 Residual limitations

- **TOCTOU:** a symlink swapped between check and use can still escape. A fully race-free implementation requires `openat`/`O_NOFOLLOW`-style platform APIs; documented, not claimed.
- `std::process` is not confined - a program can still read files by spawning a process. C1-03 covers the fs API only; process capability is a C1-04 concern.
- FFI/C-ABI file access is outside the sandbox.
- Absolute-path CLI access remains by design (FS-1 rule 3).
- The `target/`-style relative paths now resolve through the canonical root, so error messages show absolute Windows verbatim paths (`\\?\C:\...`) - cosmetic.

## 5. Request resource protection (C1-05, C1-06)

- **Body limit (TESTED):** `DefaultBodyLimit::max(2 MB)` rejects oversized payloads with 413 before the extractor buffers them; chunked bodies are covered by the same limit because it applies to the body stream.
- **Request timeout (TESTED):** a 504 is returned when the route future exceeds the deadline. The test proves the response arrives well before the slow handler finishes.
- **Honest timeout semantics:** the timeout does NOT cancel already-running blocking VM work. This is stated in source docs and here; no cancellation is claimed.
- **Handler concurrency (TESTED at mechanism level):** permits = 2 x CPU cores; saturation returns 503 immediately; permits are owned by the blocking task and released only when it ends, which prevents unbounded blocking-thread growth from timed-out handlers.
- **Residual:** the semaphore covers NXL-authored handlers only; ordinary axum routes in a NUF app are not bounded by it. A timed-out handler continues to consume CPU until it finishes.

## 6. Trust boundaries

| Boundary | Trusted | Untrusted |
|---|---|---|
| HTTP client → NUF server | - | request path, query, headers, body, cookies |
| NUF server → NXL handler | route config, project files | request-derived VM map |
| NXL handler → OS | code authored by the developer | values derived from the request |
| NXL program → VM stdlib | the program | fs/http paths it computes |
| VM → JS backend | - | cross-backend: JS lacks these std namespaces |
| Package sources → build | registry checksums | third-party package content |

The C1 policies treat NXL handler code as trusted but every *value* it receives as untrusted; the Strict policy is therefore installed for the whole handler invocation.

## 7. Verification status

- Session security: unit-tested (8 tests).
- Address policy: unit-tested (3 tests incl. mapped IPv6).
- Filesystem policy: unit-tested (2 tests incl. symlink where permitted).
- Semaphore: unit-tested (1 test).
- Body limit/timeout: integration-tested (3 tests).
- Strict-mode end-to-end SSRF through a real handler: DEFERRED.
- Overload end-to-end: DEFERRED.
- macOS/Linux execution: BLOCKED locally; CI evidence required.

## 8. Remaining risks

1. Capability model still unenforced (C1-04).
2. No TLS in `std::http` (C1-07) - plaintext only.
3. TOCTOU on filesystem checks.
4. Blocking work not cancellable.
5. No rate limiting (C2-03) - the body limit and handler cap reduce but do not remove DoS exposure.
6. Sessions in memory only, cookie attributes unenforceable by the framework.
7. NLS intermittent stdio failure (unrelated, unresolved).
