//! Resolve an entry's package boundary before linking the graph.
use super::ModuleLoader;
use crate::{ast::Program, modules::path};
use std::path::Path;
impl ModuleLoader {
    pub(in crate::modules) fn load_entry(&mut self, entry: &Path) -> Result<Program, String> {
        let entry = path::entry(entry)?;
        let root = path::package_root(&entry)?;
        let module = self.load(&entry, &root)?;
        Ok(Program {
            imports: Vec::new(),
            exports: Vec::new(),
            stmts: module.stmts,
        })
    }
}
