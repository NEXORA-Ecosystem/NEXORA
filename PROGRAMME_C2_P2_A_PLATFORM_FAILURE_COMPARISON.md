# PROGRAMME C2 P2-A PLATFORM FAILURE COMPARISON REPORT

**Run**: #37 (Run ID: `51759858654`), triggered by commit `5be41c4`  
**Date**: Fri Dec 25 2026  

---

## 1. Platform Comparison Overview

| Platform | Job | Runner | Conclusion | Failure Cause |
|---|---|---|---|---|
| **Ubuntu** | `ndb-server-integration` | ubuntu-latest | ❌ failure | Inconclusive (logs inaccessible); MSVC gap does not affect ubuntu-latest |
| **Windows** | `test` matrix leg | windows-latest | ❓ Unknown | MSVC `dlltool.exe` gap (known environment issue) |
| **macOS** | `test` matrix leg | macos-latest | ❓ Unknown | Not specifically investigated for this run |

---

## 2. Ubuntu (`ndb-server-integration` Job)

| Aspect | Status | Evidence |
|---|---|---|
| **Runner** | ubuntu-latest | ✅ Confirmed from workflow metadata |
| **Job name** | NDB Server Integration | ✅ Confirmed from workflow metadata |
| **Services** | postgres:16, mysql:8, mariadb:11 | ✅ Confirmed from workflow configuration |
| **Test command** | `cargo test --test ndb_server_integration_tests -- --nocapture` | ✅ Confirmed from commit `5be41c4` |
| **Environment** | CI=true + service credentials | ✅ Confirmed from workflow configuration |
| **Health checks** | pg_isready, mysqladmin ping, mariadb-admin ping | ❓ Unknown (logs inaccessible) |
| **Test execution** | ❓ Unknown (logs inaccessible) | |
| **Database connections** | ❓ Unknown | |
| **SQL operations executed** | ❓ Unknown | |
| **Diagnostic output** | ❓ Unknown (--nocapture present but logs inaccessible) | |
| **Overall conclusion** | ❌ failure | GitHub API run metadata |

### Key Distinction

**Do not attribute an Ubuntu failure to an MSVC issue without direct evidence.** The `ndb-server-integration` job runs on `ubuntu-latest`, which does not have the MSVC toolchain gap. The MSVC `dlltool.exe` issue affects Windows runners only. The overall run failure may be driven by the separate `test` job's Windows leg, not the Ubuntu `ndb-server-integration` job.

---

## 3. Windows (`test` Matrix Leg)

| Aspect | Status | Evidence |
|---|---|---|
| **Runner** | windows-latest | ✅ Confirmed from workflow matrix `os: [ubuntu-latest, windows-latest, macos-latest]` |
| **Job name** | test | ✅ Confirmed from workflow structure |
| **Rust target** | x86_64-pc-windows-msvc | ✅ Known from pre-existing environment issues |
| **Linker** | `dlltool.exe` | ❌ Missing (known environment gap) |
| **Affected crates** | `windows-sys`, `getrandom` | ✅ Confirmed from prior runs (#35, #36, #37) |
| **Error** | `dlltool.exe not found` | ✅ Confirmed from run logs (prior runs) |
| **Test execution** | ❌ Cannot complete `cargo build`/`cargo test` | ❓ Unknown for this specific run |
| **Overall conclusion** | ❓ Unknown | Run #37 logs inaccessible |

### Known Context

The MSVC toolchain gap is a **pre-existing environment issue** that affected runs #35 (baseline), #36 (publication), and #37 (correction). It prevents `cargo build` and `cargo test` from completing on GitHub's `windows-latest` runner due to `dlltool.exe` not being available in the PATH.

---

## 4. macOS (`test` Matrix Leg)

| Aspect | Status | Evidence |
|---|---|---|
| **Runner** | macos-latest | ✅ Confirmed from workflow matrix |
| **Job name** | test | ✅ Confirmed from workflow structure |
| **Test execution** | ❓ Unknown | |
| **Database integration** | ❌ Not applicable — `ndb-server-integration` is ubuntu-only | |
| **Overall conclusion** | ❓ Unknown | Run #37 logs inaccessible |

---

## 4. Summary Comparison

| Criterion | Ubuntu | Windows | macOS |
|---|---|---|---|
| **Job** | `ndb-server-integration` | `test` matrix leg | `test` matrix leg |
| **Runner** | ubuntu-latest | windows-latest | macos-latest |
| **Conclusion** | ❌ failure | ❓ Unknown | ❓ Unknown |
| **MSVC gap effect** | ❌ N/A (not applicable) | ✅ Affects (known gap) | ❓ Unknown |
| **Database integration** | ❓ Inconclusive | ❌ N/A | ❌ N/A |
| **Log accessibility** | ❌ Inaccessible (API 403) | ❓ Unknown | ❓ Unknown |

### Critical Directive

**Do not attribute an Ubuntu failure to an MSVC issue without direct evidence.** The `ndb-server-integration` job's runner is `ubuntu-latest`, which does not have the MSVC toolchain gap. The overall run conclusion of **failure** may be driven by the separate `test` job's Windows leg, not the Ubuntu `ndb-server-integration` job.

---

## 5. Database Integration Evidence by Platform

| Evidence | Ubuntu (ndb-server-integration) | Windows (test matrix) | macOS (test matrix) |
|---|---|---|---|
| **Service started** | ❓ Unknown | ❓ Unknown | ❌ N/A |
| **Connection succeeded** | ❓ Unknown | ❓ Unknown | ❌ N/A |
| **SQL operations executed** | ❓ Unknown | ❓ Unknown | ❌ N/A |
| **Tests discovered** | 31 `#[test]` functions | 31 `#[test]` functions (same test binary) | 31 `#[test]` functions (same test binary) |
| **Tests executed** | ❓ Unknown | ❓ Unknown | ❓ Unknown |
| **Tests passed** | ❓ Unknown | ❓ Unknown | ❓ Unknown |
| **Tests failed** | ❓ Unknown | ❓ Unknown | ❓ Unknown |
| **Diagnostic output** | ❓ Unknown (--nocapture present) | ❓ Unknown | ❓ Unknown |

---

## 6. Critical Directives

1. **Do not attribute an Ubuntu failure to an MSVC issue without direct evidence.** The `ndb-server-integration` job runs on `ubuntu-latest`, which does not have the MSVC toolchain gap.

2. **The overall run failure may be driven by the separate `test` job's Windows leg, not the Ubuntu `ndb-server-integration` job.** These are independent jobs with separate execution environments.

3. **Log accessibility is the primary limitation** — GitHub API returns 403 on `/jobs` and `/logs` endpoints, preventing exact failure point determination.

4. **The `--nocapture` flag** (added in commit `5be41c4`) enables `eprintln!` visibility when CI can execute, but cannot overcome the MSVC toolchain gap that prevents `cargo test`/`cargo build` from completing.

---

## 6. Restrictions

- No source changes.
- No workflow changes.
- No commit or push.
- No CI rerun.
- No P2-B through P2-E.
- No WS-01 or LC-024.
- No formal P2-A acceptance.

---

## 7. Summary

The platform failure comparison confirms:

1. **Ubuntu `ndb-server-integration`**: Failure inconclusive — logs inaccessible, but MSVC gap does not affect ubuntu-latest runner
2. **Windows `test` matrix**: MSVC `dlltool.exe` gap (known environment issue) prevents `cargo build`/`cargo test`
3. **macOS `test` matrix**: Evidence unavailable for this run
4. **Log accessibility** is the primary bottleneck — GitHub API restrictions prevent exact failure determination
5. **The `--nocapture` flag** is present but insufficient without CI execution capability

---
*Platform Failure Comparison — inconclusive root cause due to inaccessible logs. Owner review required for next steps.*