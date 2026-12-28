# Changelog

All notable changes to `ce-net-distributed-host` (`ce_net_distributed_host`) are documented in this file.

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
