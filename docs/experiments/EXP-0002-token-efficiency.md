# EXP-0002: Token efficiency

- Status: Planned
- Target cycle: 5

## Question

Does relevant Narel semantic context reduce agent context, output, and repair
loops while preserving final correctness?

## Method

Use equivalent validation, state, transition, invariant, and navigation tasks
against conventional native frontend source and Narel semantics. Fix model,
prompt, budget, acceptance tests, and tokenizer per comparison. Retain inputs
and outputs. Measure tokens, retries, build/test failures, semantic errors,
elapsed time, and correctness; report distributions and failures.

## Falsification

H1–H3 fail if reductions are absent, correctness worsens, or repair/elapsed
cost offsets context savings.

## Results

Not started. No token-efficiency claim is currently supported.

