//! Embedded, external, and data-URI texture resources have the same native result.
use super::support::*;

#[path = "equivalence/glb.rs"]
mod glb;
#[path = "equivalence/jpeg_uri.rs"]
mod jpeg_uri;
#[path = "equivalence/png_uri.rs"]
mod png_uri;

#[path = "equivalence/jpeg_glb.rs"]
mod jpeg_glb;
