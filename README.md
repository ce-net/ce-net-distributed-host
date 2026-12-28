# ce-net-distributed-host

Open distributed public `ce://` hosting and self-certifying links in pure Blood `v0.0.23` (`caps: []`, zero hardcoded fleet nodes, zero central registrar).

## Architecture

- **`src/naming.blood`**:
  - `Visibility` (`Private`, `Invited`, `Org`, `Public`)
  - `HostRecord` — signed, content-addressed peer hosting announcement
  - `self_certifying_uri(owner_pk_hex, slug)` — derives collision-free `ce://<first12hex>.<slug>` links directly from the publisher's 64-hex public key
  - `validate_host_record(rec, now_s)` — fail-closed validation of slug, 64-hex owner PK, 64-hex content digest, 128-hex signature, non-empty peer addresses, non-zero TTL, and expiry
- **`src/resolve.blood`**:
  - `CallerAccess` (`Anonymous`, `InvitedPeer`, `OrgMember`, `Owner`)
  - `ResolvedHost` — verified peer endpoint with canonical URI, digest, and owner PK
  - `can_access(vis, caller)` — strict CE-SCOPE-20 access matrix
  - `resolve_distributed(records, slug, caller, now_s)` — resolves valid, non-expired, access-permitted peers across independent third-party relays while rejecting tampered/mismatched replicas and failing closed on split-brain ties
- **`src/tests.blood`**: comprehensive VM test suite

## Verification

```sh
blood test --engine vm
blood check
blood lint
```
