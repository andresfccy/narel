//! Deterministic Web Platform lowering and code generation boundary.
//!
//! Code generation begins in Cycle 2. This crate exists now only to make the
//! intended dependency direction executable.

/// Returns the specification version visible to the future web target.
#[must_use]
pub const fn specification_version() -> &'static str {
    narel_core::SPECIFICATION_VERSION
}

#[cfg(test)]
mod tests {
    #[test]
    fn depends_inward_on_core() {
        assert_eq!(super::specification_version(), "0.1");
    }
}
