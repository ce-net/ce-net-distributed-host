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
| `src/tests.blood` | 11 VM unit & adversarial tests | Full coverage of self-certifying URIs, visibility matrix, consensus hijack defense & split-brain handling |

## Integration Guide

### Blood Package Integration

Add `ce_net_distributed_host` as a local or workspace `Dep` in your `package.blood` and call `naming.self_certifying_uri`, `naming.validate_host_record`, `resolve.can_access`, and `resolve.resolve_distributed` directly with zero capability grants (`caps: []`).

### Building Native / Wasm Artifacts

```sh
blood build ce_net_distributed_host --release --opt 3
```

Because `ce_net_distributed_host` requires `caps: []`, it runs identically inside the Blood VM, native binaries, and sandboxed Wasm cells.

## Contributing & License

- See [CONTRIBUTING.md](CONTRIBUTING.md) for Blood `0.0.23` setup, PR checks, and publishing to the CE-Net Capability Graph via `ce-market-cli contribute`.
- See [CHANGELOG.md](CHANGELOG.md) for release and security hardening history.
- Licensed under the [MIT License](LICENSE).
