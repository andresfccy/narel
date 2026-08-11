//! Deterministic Web Platform lowering and code generation boundary.
//!
//! Code generation begins in Cycle 2. This crate exists now only to make the
//! intended dependency direction executable.

/// Returns the semantic-core phase visible to the web target.
#[must_use]
pub const fn implementation_phase() -> &'static str {
    narel_core::IMPLEMENTATION_PHASE
}

#[cfg(test)]
mod tests {
    #[test]
    fn depends_inward_on_core() {
        assert_eq!(super::implementation_phase(), "cycle-0-foundation");
    }
}
