//! HTTP-level regression coverage for whole-graph controller reload.
#![cfg(feature = "actix-web")]
#[path = "actix_module_reload/disabled.rs"]
mod disabled;
#[path = "plugin_modules/files.rs"]
mod files;
#[path = "actix_module_reload/graph.rs"]
mod graph;
#[path = "actix_module_reload/recovery.rs"]
mod recovery;
