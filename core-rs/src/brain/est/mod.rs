//! Layer 2, the estimators: valuations over the facts. They order no unit, take no budget, and read the game only
//! through `&Game` questions a memo keeps (docs/wiki/architecture.md).

pub(crate) mod arrive;
pub mod claims;
pub mod hold;
pub(super) mod raid;
pub(crate) mod walk;
