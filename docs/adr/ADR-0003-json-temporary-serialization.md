# ADR-0003: JSON as temporary serialized specification

- Status: Experimental
- Date: 2026-08-11
- Supersedes: none
- Superseded by: none

## Context

The MVP needs structured, versioned input without prematurely inventing syntax.

## Decision

Derive a minimal JSON schema from Cycle 1 fixtures. Parse it into typed,
serialization-independent semantics before verification. JSON is not the Narel
language or canonical semantic model.

## Consequences

Existing tooling and deterministic parsing lower startup cost. Verbosity and
weak authoring ergonomics are accepted temporarily. Core logic may not depend
on JSON syntax. Source preservation and a separate canonical IR remain open.

## Validation

Cycle 1 evaluates schema size, diagnostics, normalization, and Q-002/Q-007.

