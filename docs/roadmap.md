# Roadmap

Narel plans evidence-seeking cycles, not fixed releases.

## Cycle 0 — Foundation

Repository, workspace, documentation and ADR systems, minimal CLI and CI,
package/fixture structure, and explicit questions. No compiler behavior.

## Cycle 1 — Semantic core

Derive a minimal versioned JSON schema from the static-page scenario. Add typed
semantic types, parsing with source context, normalization, verification,
structured diagnostics, invalid fixtures, and unit/property tests. Exit when a
valid fixture inspects deterministically and invalid references fail clearly.

## Cycle 2 — Native Web compiler

Add deterministic HTML generation, disclosure and form fixtures, one stateful
fixture, minimal JS only for genuine state, zero JS otherwise, and golden tests.

## Cycle 3 — Verification and conformance

Add browser behavior and accessibility tests, reproducibility checks, expanded
semantic rules, baseline metrics, output-size reporting, and mutation-tooling
evaluation.

## Cycle 4 — Distribution

Experimentally select and implement the minimum native-binary/npm bridge. Test
locally packed installation with Node and pnpm; test Bun explicitly before
claiming support. Do not publish automatically.

## Cycle 5 — AI-efficiency experiment

Compare equivalent source-edit and semantic-edit tasks: validation, state,
transition, invariant, and navigation changes. Measure context/output tokens,
retries, build/test failures, semantic errors, elapsed time, and correctness.

Post-MVP possibilities include semantic dependency extraction and patches,
diff review, framework exporters with conformance tests, human/compact DSLs,
adaptive autonomy, and additional targets. Evidence from earlier cycles decides
their order.

