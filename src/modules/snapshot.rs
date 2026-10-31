//! Immutable, Send-safe source graph for worker-local parsing and last-good reload.
//! Captures resolved paths and text, not Rc-based ASTs or executable host state.
use super::{load::ModuleLoader, path};
use crate::ast::Program;
use std::{
    collections::BTreeMap,
    path::{Path, PathBuf},
};

#[derive(Clone, PartialEq, Eq)]
pub(crate) struct ModuleSnapshot {
    entry: PathBuf,
    root: PathBuf,
    sources: BTreeMap<PathBuf, String>,
    imports: BTreeMap<(PathBuf, String), PathBuf>,
}
impl ModuleSnapshot {
    pub(crate) fn capture(entry: &Path) -> Result<Self, String> {
        let entry = path::entry(entry)?;
        let root = path::package_root(&entry)?;
        let mut loader = ModuleLoader::new();
        loader.load(&entry, &root)?;
        Ok(Self {
            entry,
            root,
            sources: loader.sources,
            imports: loader.imports,
        })
    }
    pub(crate) fn program(&self) -> Result<Program, String> {
        let mut loader = ModuleLoader {
            stack: Vec::new(),
            sources: self.sources.clone(),
            imports: self.imports.clone(),
            frozen: true,
        };
        let module = loader.load(&self.entry, &self.root)?;
        Ok(Program {
            imports: Vec::new(),
            exports: Vec::new(),
            stmts: module.stmts,
        })
    }
}

#[cfg(test)]
mod tests;
