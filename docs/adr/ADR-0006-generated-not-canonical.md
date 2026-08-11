# ADR-0006: Generated implementation is not canonical source

- Status: Accepted
- Date: 2026-08-11
- Supersedes: none
- Superseded by: none

## Context

Repeated inference from generated implementation defeats explicit semantics.

## Decision

The specification and semantic model are canonical. Generated files are
disposable, reproducible artifacts and normally must not be hand-edited.

## Consequences

All intended behavior must be expressible semantically. Escape hatches and
generated-source debugging require explicit policy.

## Validation

Golden and reproducibility tests must regenerate byte-identical artifacts.

