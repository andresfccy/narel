//! Semantic model, canonical IR, and deterministic verification boundaries.
//!
//! Cycle 0 intentionally defines no semantic primitives. Cycle 1 must derive
//! them from fixtures and record the specification/IR boundary decision.

/// Identifies the current foundation-only implementation phase.
pub const IMPLEMENTATION_PHASE: &str = "cycle-0-foundation";

#[cfg(test)]
mod tests {
    use super::IMPLEMENTATION_PHASE;

    #[test]
    fn phase_is_explicit() {
        assert_eq!(IMPLEMENTATION_PHASE, "cycle-0-foundation");
    }
}
