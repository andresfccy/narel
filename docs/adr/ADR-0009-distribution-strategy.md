# ADR-0009: Distribution strategy

- Status: Proposed
- Date: 2026-08-11
- Supersedes: none
- Superseded by: none

## Context

Frontend users expect npm-compatible installation while the compiler remains Rust.

## Decision

For Cycle 0, keep a private `narel-local` thin-dispatch package. In Cycle 4,
compare native binary dispatch, Node-API bindings, and WASM before selecting a
public architecture. Do not claim or publish under an unverified package name.

## Consequences

The package can be packed structurally but is not usable until binaries exist.
License, namespace, platform matrix, and release workflow remain unresolved.

## Validation

Measure complexity, startup, package size, release cost, cross-platform support,
and real Node, pnpm, and Bun installation/behavior from local tarballs.

