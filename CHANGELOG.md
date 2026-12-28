# Changelog

All notable changes to `ce-net-distributed-host` (`ce_net_distributed_host`) are documented in this file.

## [0.2.0] - 2026-12-28

### Added
- **C-ABI FFI Parity (`src/ffi.blood`, `package.blood`)**: Added `ffi: Ffi { symbols: ["cndh_*"] }` and fail-closed C-ABI exports `cndh_can_access(vis_code: u8, caller_code: u8) -> u8` and `cndh_is_valid_slug(slug_utf8: [u8]) -> u8`.
- **Drop-In Rust Bindings (`bindings/`)**: Added `bindings/ce_net_distributed_host.rs` (`Visibility`, `CallerAccess`, `can_access`, `can_access_raw`, `is_valid_slug`, `is_valid_slug_bytes`, `last_trap_code`) and `bindings/build_rs_snippet.rs`.
- **FFI Tests (`src/tests.blood`)**: Added VM tests verifying the full 16-case `CE-SCOPE-20` matrix, unknown-code fail-closed denial, slug validation, and invalid UTF-8 rejection (13/13 VM tests passing).

## [0.1.0] - 2026-12-28

### Security Hardening (`46df6f8`)
- **`resolve.blood`**: Fixed visibility-split consensus hijack so unauthorized records cannot poison quorum selection.
- **`naming.blood`**: Blocked control characters in `peer_addrs`, rejected future `issued_at_s` timestamps, and tightened slug validation.
- Added adversarial regression tests in `src/tests.blood` (11/11 VM tests passing).

### Added (`8202981`)
- Initial pure Blood `v0.0.23` (`caps: []`) implementation:
  - `naming.blood`: `Visibility` (`Private`, `Invited`, `Org`, `Public`), `HostRecord`, collision-free `self_certifying_uri(owner_pk_hex, slug)`, and fail-closed `validate_host_record`.
  - `resolve.blood`: `CallerAccess`, `ResolvedHost`, full 16-case `CE-SCOPE-20` `can_access` matrix, and quorum-first `resolve_distributed` with split-brain tie rejection.
  - `tests.blood`: VM test suite covering naming, visibility enforcement, and distributed relay resolution.
