# ce-net-distributed-host (`ce_net_distributed_host`)

Decentralized, self-certifying `ce://` hosting and quorum-first multi-peer resolution in pure Blood `v0.0.23` (`caps: []`, zero hardcoded nodes, zero central registrar).

## Architecture Overview

`ce_net_distributed_host` enables any peer to publish and resolve `ce://` sites across independent relays without DNS or a central registry:

- **Self-Certifying Naming (`naming`)**: Derives collision-free `ce://<first12hex>.<slug>` URIs directly from the publisher's 64-hex Ed25519 public key and enforces fail-closed validation on slugs, digests, signatures, peer addresses, and timestamps.
- **Quorum-First Resolution & `CE-SCOPE-20` Access (`resolve`)**: Enforces the full 16-case `Visibility x CallerAccess` matrix (`Private`, `Invited`, `Org`, `Public`) *before* tallying relay consensus so unauthorized or tampered replicas cannot hijack resolution, and fails closed on split-brain ties.

## Quickstart

```sh
blood test --engine vm
```

Run the full local verification suite:

```sh
blood test --engine vm && blood check && blood lint
```

## Modules

| Module | Key Types & Functions | Responsibility |
| --- | --- | --- |
| `src/naming.blood` | `Visibility`, `HostRecord`, `self_certifying_uri`, `validate_host_record` | Self-certifying `ce://<pk12>.<slug>` derivation & fail-closed record validation (slug, hex keys/digests/sigs, peer addr control-char guard, TTL & future-timestamp rejection) |
| `src/resolve.blood` | `CallerAccess`, `ResolvedHost`, `can_access`, `resolve_distributed` | Strict 16-case `CE-SCOPE-20` access control & visibility-filtered quorum-first relay resolution with split-brain tie rejection |
| `src/ffi.blood` | `cndh_can_access`, `cndh_is_valid_slug` | Fail-closed C-ABI `@export` surface (`ffi: Ffi { symbols: ["cndh_*"] }`) for Rust and C hosts |
| `src/tests.blood` | 13 VM unit, FFI & adversarial tests | Full coverage of self-certifying URIs, visibility matrix, C-ABI FFI surface, consensus hijack defense & split-brain handling |

## FFI & Integration Guide

### Build Static Library & C Header

```sh
blood build ce_net_distributed_host --release --opt 3 \
  --emit staticlib --emit-header include/ce_net_distributed_host.h \
  -o dist/libce_net_distributed_host.a
```

### Rust Integration

Drop-in Rust bindings live in `bindings/`:

- **`bindings/ce_net_distributed_host.rs`**: Safe Rust wrappers (`Visibility`, `CallerAccess`, `can_access`, `can_access_raw`, `is_valid_slug`, `is_valid_slug_bytes`, `last_trap_code`) over `libce_net_distributed_host.a`.
- **`bindings/build_rs_snippet.rs`**: Drop-in `build.rs` supporting prebuilt `CE_NET_DISTRIBUTED_HOST_LIB_DIR` or on-demand `blood build ce_net_distributed_host --release --opt 3 --emit staticlib`.

### Blood Package Integration

Add `ce_net_distributed_host` as a local or workspace `Dep` in your `package.blood` and call `self_certifying_uri`, `validate_host_record`, `can_access`, and `resolve_distributed` directly with zero capability grants (`caps: []`).

## Contributing & License

- See [CONTRIBUTING.md](CONTRIBUTING.md) for Blood `0.0.23` setup, PR checks, and publishing to the CE-Net Capability Graph via `ce-market-cli contribute`.
- See [CHANGELOG.md](CHANGELOG.md) for release and security hardening history.
- Licensed under the [MIT License](LICENSE).
