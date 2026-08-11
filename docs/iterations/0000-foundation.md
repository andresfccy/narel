# Iteration 0000: Foundation

## Goal

Create a small, buildable, documented foundation that makes thesis, boundaries,
decisions, unknowns, and the next experimental cycle explicit.

## Scope

Repository and CI structure; three-crate Rust workspace; CLI help/version and
honest command placeholders; private package dispatcher; constitution,
architecture, roadmap, ADRs, questions, tests/metrics/distribution guidance;
fixture and benchmark scaffolding.

## Non-goals

Semantic schema/types, parsing, verifier behavior, code generation, DSL,
framework exporters, runtime, AI SDK, autonomy, publishing, or license choice.

## Decisions

ADRs 0001–0008 accepted; JSON serialization remains Experimental; distribution
ADR 0009 remains Proposed. Rust 1.97.1 is pinned as the stable release current
on 2026-08-11.

## Experiments

EXP-0001 through EXP-0003 were specified but not executed.

## Metrics collected

Foundation check results only: four Rust unit tests passed; the CLI reported
`narel 0.0.0`; the private package produced a local tarball. No compiler,
output, behavior, accessibility, performance, or token metrics exist.

## Results

`cargo fmt --all --check`, strict workspace Clippy, all workspace tests, pnpm's
frozen offline install, package syntax checks, and `git diff --check` passed.
`pnpm pack` created `/private/tmp/narel-local-0.0.0.tgz`. The Rust toolchain was
installed only to verify the repository. GitHub creation/push was not attempted
because `gh auth status` reported an invalid token.

## Problems discovered

The host initially had no Rust toolchain. GitHub CLI credentials exist for
`andresfccy`, but the token is invalid. Public repository creation is blocked.

## Open questions created/closed

Q-001 through Q-008 (P0), Q-101 through Q-110 (P1), and Q-201 through Q-208
(P2) created. None closed.

## Next cycle

Use only the static-page fixture to derive the smallest versioned JSON schema,
typed model, source-aware parser, normalization rule, inspect output, and one
structured invalid-spec diagnostic.
