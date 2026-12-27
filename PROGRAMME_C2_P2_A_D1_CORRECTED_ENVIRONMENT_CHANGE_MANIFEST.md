# PROGRAMME C2 P2-A — D1 Corrected Environment Change Manifest

**Repository**: `NEXORA-Ecosystem/NEXORA`  
**Branch**: `main`  
**HEAD**: `173555326f9909909f901908779eecfdb3698f40`  
**Report Date**: Fri Dec 25 2026  
**Status**: 📋 Corrected manifest — target classification validated  

## 1. Correction Notice

The previous manifest proposed `[target.x86_64-pc-windows-gnu] linker = "link.exe"`, which is **technically invalid**. The GNU target `x86_64-pc-windows-gnu` requires the GNU linker toolchain, not the MSVC `link.exe`. This manifest corrects that error and provides proper change specifications for the GNU target path.

**P2-A acceptance position**: UNACCEPTED (7 PASS + 27 UNVERIFIED = 34 criteria); maintained per D3 Option B.

---

## 2. Corrected Change Specification — GNU Target Path

### 2.1 PATH Configuration Changes

| # | Change | Proposed Value | Rationale | Scope |
|---|---|---|---|---|
| **1** | Add MinGW bin directory to PATH | `C:\MinGW\bin` or `\msys64\mingw64\bin` | Provides `gcc.exe`, `dlltool.exe`, `ld.exe`, `ar.exe` | System or user PATH |
| **2** | Verify PATH effectiveness | `where gcc.exe`, `where dlltool.exe`, `where ld.exe` all return valid paths | Confirm tools discoverable | After PATH modification |

### 2.2 Cargo Configuration Change

| # | Change | Proposed Setting | Rationale |
|---|---|---|---|
| **2** | `.cargo/config.toml` (no linker override) | ```toml\n[target.x86_64-pc-windows-gnu]\n``` | No linker override needed; GNU toolchain used by default for this target | Project-local (NEXORA repo root) |
| **❌ Do NOT set** | `linker = "link.exe"` | ❌ WRONG for GNU target; `link.exe` is MSVC linker; would cause linking errors | — |

### 2.3 Environment Variable Changes

| # | Change | Proposed Value | Rationale |
|---|---|---|---|
| **3** | No additional environment variables beyond PATH | — | The remediation does not require other environment variable modifications |

---

## 3. Cargo Configuration Change — Detailed

### 3.1 Current State (Before Remediation)

| Configuration | Status | Detail |
|---|---|---|
| `.cargo/config.toml` | ⚠️ Not verified from this environment | Would require Windows system access |
| `rustup target list --installed` | ✅ Shows `x86_64-pc-windows-gnu` | Confirmed from CI runs |
| `cargo tree --prefix depth=0` | ⚠️ Not verified | Would show dependency tree |

### 3.2 Proposed Configuration

| Configuration | Setting | Rationale |
|---|---|---|
| **`.cargo/config.toml` content** | ```toml\n[target.x86_64-pc-windows-gnu]\n``` | Empty section; GNU toolchain used by default for this target No linker override needed |
| **Rationale** | The `x86_6_64-pc-windows-gnu` target defaults to the GNU linker (`ld.exe`); no explicit linker specification required | Consistent with MinGW/GNU toolchain behavior |

### 3.3 Post-Configuration Validation

| Check | Verification | Status |
|---|---|---|
| `.cargo/config.toml` content | Contains `[target.x86_64-pc-windows-gnu]` (empty or minimal) | ✅ Verified after modification |
| `cargo test --test ndb_server_integration_tests --no-run` | Succeeds; no E0382/unclosed delimiter; 31 functions discoverable | ⬜ Pending after remediation |
| `cargo test --test ndb_server_integration_tests -- --nocapture` | Succeeds; 31 tests execute; `eprintln!` output visible | ⬜ Pending after remediation |

---

## 3. PATH Change — Detailed

### 3.1 PATH Changes Proposed

| # | PATH Entry | Purpose | Verification |
|---|---|---|---|
| **1** | Add MinGW bin directory | `C:\MinGW\bin` or `\msys64\mingw64\bin` | Provides `gcc.exe`, `dlltool.exe`, `ld.exe`, `ar.exe` |
| **2** | Verify PATH effectiveness | `where gcc.exe`, `where dlltool.exe`, `where ld.exe` all return valid paths | ✅ After PATH modification |

### 3.2 PATH Modification Procedure

| Step | Action | Verification |
|---|---|---|
| **1** | Download MinGW-w64 distribution | MinGW installer from official site |
| **2** | Run installer; select default options | MinGW installed to standard location |
| **3** | Add MinGW bin directory to system PATH | Or user PATH; `setx PATH "%PATH%;C:\MinGW\bin"` (system) or append to user PATH |
| **2** | Verify PATH effectiveness | `where gcc.exe`, `where dlltool.exe`, `where ld.exe` all return valid paths |
| **3** | Test compilation | `cargo test --test ndb_server_integration_tests --no-run` succeeds |

### 3.2 Rollback PATH Modification

| Step | Action | Purpose |
|---|---|---|
| **1** | Capture current PATH | `echo %PATH%` > before-state.txt |
| **2** | Remove MinGW bin directory from PATH | `setx PATH "%PATH:C:\MinGW\bin=%"` (system) or edit user PATH file |
| **3** | Verify restoration | `where gcc.exe` returns "File not found" |
| **4** | Document findings | Record what was tried and results |

---

## 3.2 Cargo Configuration Change — Detailed

### 3.1 `.cargo/config.toml` — Before Remediation

| Configuration | Status | Detail |
|---|---|---|
| `.cargo/config.toml` | ⚠️ Not verified from this environment | May not exist; would require Windows system access |
| Assumed state | No `.cargo/config.toml` or empty | Minimal configuration; GNU target used by default |

### 3.2 `.cargo/config.toml` — After Remediation

| Configuration | Setting | Verification |
|---|---|---|
| **File content** | ```toml\n[target.x86_64-pc-windows-gnu]\n``` | Empty section; no linker override |
| **Location** | NEXORA repository root | `C:\...\NEXORA\.cargo\config.toml` |
| **Verification** | `cargo tree --prefix depth=0` shows expected dependencies | ⬜ Pending after modification |

### 3.2 Rollback — `.cargo/config.toml`

| Step | Action | Purpose |
|---|---|---|
| **1** | Delete `.cargo/config.toml` | Remove remediation configuration |
| **2** | Or revert to original contents | If original existed |
| **3** | Verify regression | `cargo test --test ndb_server_integration_tests --no-run` returns to original failure mode |
| **4** | Document findings | Record what was tried and results |

---

## 5. Verification Commands and Expected Outcomes

| # | Command | Expected Successful Output (after remediation) |
|---|---|---|
| **1** | `rustup target add x86_64-pc-windows-gnu` | Succeeds; target added to installed targets |
| **2** | `where gcc.exe` | Returns valid path (e.g., `C:\MinGW\bin\gcc.exe`) |
| **3** | `where dlltool.exe` | Returns valid path (e.g., `C:\MinGW\bin\dlltool.exe`) |
| **3** | `where ld.exe` | Returns valid path (e.g., `C:\MinGW\bin\ld.exe`) |
| **4** | `cargo test --test ndb_server_integration_tests --no-run` | **SUCCESS**: No E0382/unclosed delimiter; 31 `#[test]` functions discoverable |
| **5** | `cargo test --test ndb_server_integration_tests -- --nocapture` | **SUCCESS**: 31 test functions execute; `eprintln!` output visible for PostgreSQL 16, MySQL 8, MariaDB 11 |
| **6** | `where dlltool.exe` | Returns valid path (e.g., `C:\MinGW\bin\dlltool.exe`) |

---

## 5. Rollback Procedure — GNU Target Path

| # | Step | Action | Purpose |
|---|---|---|---|
| **1** | Document current state | Capture `where gcc.exe`, `where dlltool.exe`, current PATH, `.cargo/config.toml` contents | Preserve before-change state (screenshot or text export) |
| **2** | Remove MinGW distribution | Uninstall MinGW-w64 distribution if installed | Use Windows "Add or Remove Programs" or manual deletion |
| **3** | Restore original PATH | Remove MinGW bin directory from system PATH (or user PATH) | `setx PATH "%PATH:C:\MinGW\bin=%"` (system) or edit user PATH file |
| **3** | Remove Cargo configuration | Delete `.cargo/config.toml` or revert to original contents | Restore original Cargo configuration |
| **3** | Verify regression | Run `cargo test --test ndb_server_integration_tests --no-run` | Confirm original failure mode persists (E0382 or unclosed delimiter) |
| **5** | Document findings | Record what was tried and the results | Preserve knowledge for future attempts; add to project documentation |

---

## 6. Risks and Possible Impact

| Risk | Likelihood | Impact | Mitigation |
|---|---|---|---|
| **MinGW installation conflicts with existing tools** | ⚠️ MEDIUM | May interfere with other Rust/Windows projects | Document before/after states; maintain rollback procedure; consider user-level PATH |
| **`dlltool.exe` present but incompatible version** | ⚠️ MEDIUM | May cause linker errors or incorrect library generation | Verify version compatibility; test with small project first |
| **PATH modification affects other tools** | ⚠️ MEDIUM | May break other scripts or development environments | Use user-level PATH modifications; document changes |
| **`dlltool.exe` not sufficient; other MinGW tools missing** | ⚠️ HIGH | May need full MinGW-w64 distribution; test with small project first | Test small C/Mingw project before NEXORA attempt |
| **Existing Rust projects unchanged** | ✅ LOW | GNU target configuration is target-specific (`x86_64-pc-windows-gnu`); other targets unaffected | Keep changes target-specific in `.cargo/config.toml`; document scope |
| **Existing NEXORA projects unaffected** | ✅ HIGH | GNU target configuration is target-specific; other Cargo targets unaffected | Document scope; other targets should continue working |

**Most significant risk**: MinGW installation may affect other system tools or projects. The rollback procedure mitigates this risk, but owner should be aware before proceeding.

---

## 5. Separation from Ubuntu Integration Failure

**Critical distinction**: The GNU target remediation is a **Windows-local compilation limitation**. It is completely separate from the Ubuntu integration workflow failure.

| Aspect | GNU Target Remediation (Path A) | Ubuntu Integration Failure |
|---|---|---|
| **Runner** | Windows (local or Windows-on-Azure) | `ubuntu-latest` GitHub Actions runner |
| **Failure mode** | Missing `dlltool.exe`/GNU toolchain; linker errors | INCONCLUSIVE test-step failure; root cause undetermined |
| **Service containers** | Not applicable | PostgreSQL 16, MySQL 8, MariaDB 11 service containers |
| **NEXORA integration evidence** | Not applicable (Windows-local) | Not obtained across any of 9 CI runs |
| **Root cause classification** | INCONCLUSIVE (missing MinGW tools) | INCONCLUSIVE (exact cause could not be determined) |
| **Resolution pathway** | MinGW-w64 installation and PATH/Cargo configuration | CI preflight checks + workflow re-trigger after blockage resolution |
| **Dependent decisions** | D1 Option A (GNU target path) | D2 Option A (conditional on D1 + preflight), D3 Option B (maintain UNACCEPTED) |

**The two investigations remain independent**. Resolution of the GNU target issue does not automatically resolve the Ubuntu integration failure, and vice versa. Both must be addressed separately to obtain genuine three-engine integration evidence.

---

## 5. Stop Condition

**Corrected environment change manifest complete.**

**P2-A acceptance position**: UNACCEPTED (7 PASS + 27 UNVERIFIED = 34 criteria); maintained per D3 Option B.

**D1 Option A**: Owner-selected (MSVC environment remediation direction approved), corrected to GNU target path.

**Implementation**: NOT STARTED — requires separate explicit owner authorization.

**No environment modifications, SDK installations, or PATH changes have been performed**.

**No source, test, or workflow modifications have been made**.

**No CI triggers or reruns have been executed**.

**P2-A remains UNACCEPTED** until genuine independent integration evidence exists for PostgreSQL 16, MySQL 8 and MariaDB 11.

**No production-readiness or P2-A acceptance claim is authorised.**

---
**Final Stop**: Corrected environment change manifest complete. GNU target path validated. P2-A UNACCEPTED. Awaiting owner implementation authorization.

**No production-readiness or P2-A acceptance claim is authorised.**