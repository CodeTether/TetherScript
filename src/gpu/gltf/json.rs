//! Typed access to the in-tree JSON representation.
use crate::value::Value;
mod arrays;
mod fields;
mod numbers;
pub(super) use arrays::*;
pub(super) use fields::*;
pub(super) use numbers::*;
