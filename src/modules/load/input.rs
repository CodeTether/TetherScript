//! Capture each source and resolved edge once, or replay a frozen graph without I/O.
use super::*;
impl ModuleLoader {
    pub(in crate::modules) fn source(&mut self, path: &Path) -> Result<String, String> {
        if let Some(source) = self.sources.get(path) {
            return Ok(source.clone());
        }
        if self.frozen {
            return Err(format!(
                "module snapshot has no source for {}",
                path.display()
            ));
        }
        let source = std::fs::read_to_string(path)
            .map_err(|error| format!("can't read module {}: {error}", path.display()))?;
        self.sources.insert(path.to_owned(), source.clone());
        Ok(source)
    }
    pub(in crate::modules) fn resolve(
        &mut self,
        path: &Path,
        root: &Path,
        requested: &str,
    ) -> Result<PathBuf, String> {
        let key = (path.to_owned(), requested.to_owned());
        if let Some(target) = self.imports.get(&key) {
            return Ok(target.clone());
        }
        if self.frozen {
            return Err(format!(
                "module snapshot has no import `{requested}` in {}",
                path.display()
            ));
        }
        let target = crate::modules::path::import(path, root, requested)?;
        self.imports.insert(key, target.clone());
        Ok(target)
    }
}
