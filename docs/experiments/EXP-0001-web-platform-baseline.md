# EXP-0001: Web Platform baseline

- Status: In progress
- Target cycles: 1–3

## Question

Can a small target-independent semantic model generate correct, accessible,
minimal native output for a static page, disclosure, form, and counter?

## Method

Derive semantics from the four fixtures; compare generated artifacts with
reviewed handwritten Web equivalents. Run golden, browser, accessibility, and
determinism tests. Record spec/output/baseline bytes, files, dependencies, JS
bytes, compilation time, and failures.

## Falsification

The experiment weakens the thesis if semantics become target-specific, native
fixtures require JS, output behavior/accessibility differs, or complexity
exceeds the handwritten baseline without compensating semantic clarity.

## Results

Cycle 1 established only the semantic side of the static-page case: a 236-byte
specification parses into Document, Heading, and Text semantics and produces a
byte-identical 236-byte normalized inspection golden. Invalid version, node
type, and heading rank cases are rejected with source spans. No Web output or
baseline comparison exists yet, so the experiment's main question remains open.
