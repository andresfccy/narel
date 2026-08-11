# ADR-0007: Native browser capabilities before generated JavaScript

- Status: Accepted
- Date: 2026-08-11
- Supersedes: none
- Superseded by: none

## Context

Browsers already implement navigation, disclosure, validation, dialogs, inputs,
layout, and accessibility semantics.

## Decision

Lower to native capabilities first. Generate JavaScript only for behavior that
cannot reasonably be declarative; omit `app.js` when none is required.

## Consequences

Native fixtures target exactly zero JS and no runtime dependencies. Semantic
models must describe intent rather than framework state machinery.

## Validation

Cycles 2–3 measure output bytes and behavior for all four fixtures.

