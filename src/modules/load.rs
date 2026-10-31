//! Recursive module graph loading and cycle detection.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
mod entry;
mod input;

pub(super) struct ModuleLoader {
    pub(super) stack: Vec<PathBuf>,
    pub(super) sources: BTreeMap<PathBuf, String>,
    pub(super) imports: BTreeMap<(PathBuf, String), PathBuf>,
    pub(super) frozen: bool,
}

impl ModuleLoader {
    pub(super) fn new() -> Self {
        Self {
            stack: Vec::new(),
            sources: BTreeMap::new(),
            imports: BTreeMap::new(),
            frozen: false,
        }
    }

    pub(super) fn load(
        &mut self,
        path: &Path,
        root: &Path,
    ) -> Result<super::lower::LoadedModule, String> {
        if let Some(start) = self.stack.iter().position(|item| item == path) {
            let mut cycle = self.stack[start..].to_vec();
            cycle.push(path.to_owned());
            return Err(format_cycle(&cycle));
        }
        self.stack.push(path.to_owned());
        let result = super::load_body::load(self, path, root);
        self.stack.pop();
        result
    }
}

fn format_cycle(paths: &[PathBuf]) -> String {
    let chain = paths
        .iter()
        .map(|path| path.display().to_string())
        .collect::<Vec<_>>();
    format!("module import cycle: {}", chain.join(" -> "))
}
