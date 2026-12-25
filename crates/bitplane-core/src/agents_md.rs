//! The `AGENTS.md` that `create` leaves in the plane root for coding agents.

use crate::directories::Environment;

pub const AGENTS_MD_NAME: &str = "AGENTS.md";

/// The same for every plane.
pub const AGENTS_MD: &str = include_str!("../templates/plane-agents.md");

/// Whether `create` writes the file: yes, unless `BITPLANE_AGENTS_MD` is `0` or
/// `false`.
pub fn is_enabled(environment: &impl Environment) -> bool {
    !matches!(
        environment.var("BITPLANE_AGENTS_MD").as_deref(),
        Some("0" | "false")
    )
}
