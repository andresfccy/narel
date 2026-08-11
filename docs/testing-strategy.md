# Testing strategy

Testing is part of semantic design.

- **Unit tests:** isolate parsing, normalization, semantic rules, diagnostics,
  escaping, and lowering decisions.
- **Property tests:** introduce a small maintained dependency only where it buys
  meaningful coverage. Candidate properties include round-trip reference
  validity, normalization idempotence, invalid-reference rejection, and
  byte-identical repeated compilation.
- **Golden tests:** each example owns reviewed expected output. Snapshot updates
  must explain semantic changes; bulk acceptance is not review.
- **CLI integration:** valid verification exits 0, invalid verification exits
  nonzero, invalid builds create no output, valid builds create exact files.
- **Browser behavior:** run generated fixtures in a real browser and assert
  observable behavior rather than implementation details.
- **Accessibility:** combine deterministic semantic rules with automated checks
  against generated pages and targeted manual review.
- **Mutation testing:** evaluate maintained Rust tooling for scheduled/extended
  checks, not every local edit. EXP-0003 defines later semantic mutants.

Every behavior change follows specification → failing test → implementation →
verification. Generated output must avoid timestamps, randomness, unordered-map
iteration, and environment-dependent content.

