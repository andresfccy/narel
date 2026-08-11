# ADR-0008: Framework exporters postponed

- Status: Accepted
- Date: 2026-08-11
- Supersedes: none
- Superseded by: none

## Context

Early React, Angular, Svelte, or Astro targets could import their concepts into
the semantic core before the model is proven.

## Decision

Do not implement framework exporters during the MVP. First prove the Web
Platform target and later define semantic equivalence and driver conformance.

## Consequences

Initial interoperability is limited, while the semantic model remains target
independent. Native Web—not React—is the first benchmark baseline.

## Validation

Reconsider only after Q-005 and Cycle 3 conformance evidence.

