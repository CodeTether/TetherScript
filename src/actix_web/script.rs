//! Generation-aware controller source shared by all workers.

use std::sync::{Arc, RwLock};

use super::error::ActixPluginError;
use super::source::{ScriptSource, SourceKind};

#[derive(Clone)]
pub(super) struct ScriptSnapshot {
    pub generation: u64,
    pub source: Arc<ScriptSource>,
}

pub(super) struct ScriptState {
    pub source_kind: SourceKind,
    active: RwLock<ScriptSnapshot>,
    reload_error: RwLock<Option<String>>,
}

impl ScriptState {
    pub fn new(source_kind: SourceKind) -> Result<Self, ActixPluginError> {
        let source = source_kind.read()?;
        Ok(Self {
            source_kind,
            active: RwLock::new(ScriptSnapshot {
                generation: 1,
                source,
            }),
            reload_error: RwLock::new(None),
        })
    }

    pub fn snapshot(&self) -> ScriptSnapshot {
        self.active.read().expect("script read lock").clone()
    }

    pub fn clear_error(&self) {
        *self.reload_error.write().expect("reload error lock") = None;
    }

    pub fn activate(&self, source: Arc<ScriptSource>) {
        let mut active = self.active.write().expect("script write lock");
        *active = ScriptSnapshot {
            generation: active.generation + 1,
            source,
        };
        *self.reload_error.write().expect("reload error lock") = None;
    }

    pub fn reload_error(&self) -> Option<String> {
        self.reload_error.read().expect("reload error lock").clone()
    }

    pub fn reject(&self, error: String) {
        *self.reload_error.write().expect("reload error lock") = Some(error);
    }
}
