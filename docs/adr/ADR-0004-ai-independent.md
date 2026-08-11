# ADR-0004: AI-native but AI-independent

- Status: Accepted
- Date: 2026-08-11
- Supersedes: none
- Superseded by: none

## Context

Agents may benefit from explicit semantics, but compilation must be reliable.

## Decision

Keep verifier, inspector, and compiler deterministic and fully usable without
an LLM or provider SDK. AI may propose semantic changes above the core.

## Consequences

Narel remains reproducible and provider-neutral. Ambiguity resolution is a
separate product layer. Deterministic rules must replace probabilistic review
when possible.

## Validation

Core CI must run offline; Cycle 5 measures AI leverage separately.

