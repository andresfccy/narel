# EXP-0003: Semantic mutation testing

- Status: Planned
- Target cycle: 3 or later

## Question

Can semantic mutants reveal weak behavior/invariant tests beyond source-level
Rust mutation testing?

## Method

First evaluate a maintained Rust mutation tool for scheduled compiler testing.
Then define typed semantic operators, such as replacing `enabled iff valid`
with always enabled, negated validity, or an unrelated state. Require every
mutant to remain structurally valid; measure killed, survived, invalid, and
timed-out mutants with reproducible seeds or deterministic enumeration.

## Guardrails

Do not mutate arbitrary serialized text, silently accept snapshots, or require
an expensive mutation suite on every edit.

## Results

Not started.

