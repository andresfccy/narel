# ADR-0005: Human-in-the-loop MVP

- Status: Accepted
- Date: 2026-08-11
- Supersedes: none
- Superseded by: none

## Context

Semantic edits can be structurally valid while violating human intent.

## Decision

Treat human approval as the MVP trust boundary: assistant proposal, verifier
gate, human semantic review, then compilation. Build no autonomous execution or
multi-agent topology.

## Consequences

Reviewability takes priority over throughput. Later autonomy may increase by
risk level without changing semantic foundations.

## Validation

Future experiments must demonstrate trustworthy low-risk automation before a
superseding ADR.

