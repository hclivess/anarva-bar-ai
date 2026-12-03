//! Layer 2, the estimators: valuations over the facts. They order no unit, take no budget, and read the game only
//! through `&Game` questions a memo keeps (docs/wiki/architecture.md).

mod hold;
mod raid;
mod walk;
