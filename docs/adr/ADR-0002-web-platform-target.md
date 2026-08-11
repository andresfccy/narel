# ADR-0002: Web Platform as canonical target

- Status: Accepted
- Date: 2026-08-11
- Supersedes: none
- Superseded by: none

## Context

The thesis requires semantics independent of framework implementation detail.

## Decision

Canonical lowering targets semantic HTML, CSS where needed, and minimal standard
JavaScript. Frameworks are possible exporters, not semantic foundations.

## Consequences

Browser semantics can reduce runtime code and dependencies. Browser differences
and native capability limits require conformance testing. Framework ergonomics
must not distort the core.

## Validation

EXP-0001 and Cycles 2–3 measure behavior, accessibility, and output cost.

