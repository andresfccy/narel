# ADR-0001: Rust for the compiler core

- Status: Accepted
- Date: 2026-08-11
- Supersedes: none
- Superseded by: none

## Context

Narel needs deterministic compiler/tooling behavior, precise domain modeling,
and distributable binaries with a possible future Node/WASM bridge.

## Decision

Use stable Rust, pinned per repository, for the semantic core, verifier,
lowering, and CLI. Begin with `narel-core`, `narel-web`, and `narel-cli`; split
the core only when evidence supports another boundary.

## Consequences

Enums and exhaustive matching suit semantic models; Rust provides memory safety,
predictable performance, native binaries, and future WASM compatibility. It
also adds toolchain/cross-compilation complexity and does not guarantee good
architecture or performance. Avoid dependencies until they earn their cost.

## Validation

Revisit if Cycle 1 modeling is cumbersome or Cycle 4 distribution evidence
shows unacceptable cost.

