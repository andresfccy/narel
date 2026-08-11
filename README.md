# Narel

> Narel is an experimental semantic frontend compiler exploring whether applications can be specified as framework-independent, verifiable intent and compiled into minimal native Web Platform output.

**Status:** experimental foundation. **Codename:** Narel. No compatibility or
performance claims are made yet.

```text
Human intent
    ↓
versioned specification
    ↓
typed semantic model / canonical IR
    ↓
deterministic verification
    ↓
compiler
    ↓
HTML + optional CSS + minimal standard JavaScript
```

The Web Platform is canonical because native HTML, browser behavior, and CSS
can often satisfy intent without a runtime. JavaScript should be generated only
when behavior requires it. Rust is used for compiler-oriented modeling,
exhaustive matching, memory safety, predictable performance, and future native
binary or WASM distribution—not as a substitute for good architecture.

## What exists

- a three-crate Rust workspace expressing dependency boundaries;
- a minimal CLI with help and version output;
- a private npm-facing package prototype;
- architecture, decision, experiment, metric, and iteration records.

Parsing, semantic primitives, verification, code generation, a custom DSL,
framework exporters, AI integration, autonomous agents, and a runtime are
intentionally not implemented. `verify`, `inspect`, and `build` are visible CLI
placeholders and return a nonzero status.

## Quick start

Install the Rust toolchain pinned by `rust-toolchain.toml`, then run:

```bash
cargo test --workspace
cargo run -p narel-cli -- --version
pnpm check
```

Development checks:

```bash
cargo fmt --all --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
pnpm install --frozen-lockfile
pnpm check
```

See the [roadmap](docs/roadmap.md), [ADRs](docs/adr/README.md), and
[open questions](docs/open-questions.md). Contributors should begin with
[CONTRIBUTING.md](CONTRIBUTING.md) and [the constitution](docs/constitution.md).

