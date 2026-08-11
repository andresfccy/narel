# Narel

> Narel is an experimental semantic frontend compiler exploring whether applications can be specified as framework-independent, verifiable intent and compiled into minimal native Web Platform output.

**Status:** experimental Cycle 1 semantic slice. **Codename:** Narel. No compatibility or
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

- a typed static-document model with Heading and Text nodes;
- a span-preserving JSON 0.1 serialization boundary and structured diagnostics;
- deterministic `narel inspect <file>` normalized output;
- a private npm-facing package prototype;
- architecture, decision, experiment, metric, and iteration records.

HTML generation, styling, state, events, components, a custom DSL, framework
exporters, AI integration, autonomous agents, and a runtime are intentionally
not implemented. `verify` and `build` remain honest nonzero placeholders.

## Quick start

Install the Rust toolchain pinned by `rust-toolchain.toml`, then run:

```bash
cargo test --workspace
cargo run -p narel-cli -- --version
cargo run -p narel-cli -- inspect specs/static-page/hello.json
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
