# Iteration 0001: Minimal static semantic core

## Goal

Prove one fixture can cross JSON syntax, source-aware analysis, typed semantics,
and deterministic inspection while invalid input produces structured diagnostics.

## Scope

The exact fixture is `specs/static-page/hello.json`: Narel version 0.1, one
document, a level-one “Hello Narel” heading, and “A semantic frontend.” text.
The matching schema is `schemas/narel-0.1.schema.json`.

## Non-goals

HTML/CSS/JS generation; styling; state/effects; events/transitions; components;
imports; DSLs; frameworks; plugins; graphs; AI; runtime; npm/WASM work; and
implementation of `verify` or `build`.

## Decisions

- Admit Document, Heading, and Text because the fixture requires each. Reject
  or defer every other candidate primitive.
- Use the typed `SemanticDocument` as the current canonical IR. A second IR
  would duplicate the only normalized representation without evidence.
- Keep span-preserving JSON values and raw fields private to parsing. Semantic
  types contain meaning, not JSON/source mechanics.
- Preserve half-open UTF-8 byte offsets and derive one-based line/column data
  for diagnostics. Do not create generated-source maps.
- Keep raw HTML forbidden; an invalid `raw_html` fixture proves enforcement.
- Add `json-spanned-value`, Serde, and `serde_json` only to `narel-core` for the
  serialization boundary and deterministic inspection. No generated runtime
  dependency exists.

No architectural decision contradicted an accepted ADR, so no new ADR was needed.

## Experiments

EXP-0001 is now In progress. Only the static semantic input/inspection portion
has evidence; Web generation and handwritten comparison remain untested.

## Metrics collected

- specification: 236 bytes;
- normalized inspection: 236 bytes;
- schema: 1,287 bytes;
- five core semantic/parser/golden/property-style tests;
- two CLI integration tests plus three existing workspace tests;
- four invalid categories exercised, including malformed JSON.

No compiler performance, HTML/CSS/JS, accessibility, runtime, or token metrics exist.

## Results

Formatting, strict Clippy, all ten Rust tests, frozen offline pnpm installation,
package checks, and `git diff --check` passed. Manual valid inspection emitted
the reviewed golden with exit 0. Manual invalid-heading inspection emitted
`NAR103` at line 5, column 37 with help and exited nonzero.

## Problems discovered

- The cycle brief named `docs/testing.md`; the repository's existing governing
  document is `docs/testing-strategy.md`, which was used without duplicating it.
- Dependency resolution required a one-time network fetch; subsequent tests run offline.

## Open questions created/closed

- Q-001 remains Investigating: only static primitives have evidence.
- Q-002 is Decided provisionally in favor of `SemanticDocument` as canonical IR.
- Q-006 is Decided for MVP: no raw HTML escape hatch.
- Q-007 remains Investigating beyond diagnostic spans.
- Q-003, Q-004, Q-005, and Q-008 were not advanced.

## Next cycle

Cycle 2 should begin only after the static fixture/schema/inspection contract is
accepted. Its smallest slice is deterministic semantic HTML for this fixture,
with escaping, a reviewed golden, exactly one `index.html`, and zero CSS/JS.
