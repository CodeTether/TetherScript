//! Malformed assets and budgets are rejected before GPU allocation.
use super::support::*;

#[path = "validation/budgets.rs"]
mod budgets;
#[path = "validation/images.rs"]
mod images;
#[path = "validation/resources.rs"]
mod resources;
#[path = "validation/samplers.rs"]
mod samplers;
#[path = "validation/views.rs"]
mod views;
