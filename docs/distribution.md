# Distribution

Desired shape:

```text
npm / pnpm / Bun package → thin dispatcher → Rust compiler binary
```

Cycle 0 provides a private package named `narel-local`. It deliberately does
not claim the public `narel` namespace, bundle a binary, or promise Node, pnpm,
Bun, platform, or architecture coverage. The Rust compiler does not depend on
Node.

ADR-0009 remains Proposed. Cycle 4 must compare platform-specific native
binaries, Node-API, and WASM using startup time, implementation complexity,
package size, cross-platform coverage, Node/pnpm/Bun compatibility, and release
complexity. Before publication: investigate name ownership, select a license,
pack a tarball, install it into clean local Node/pnpm/Bun fixtures, and exercise
the actual binary. No automatic publication is configured.

