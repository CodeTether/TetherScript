//! Script initialization and conventional main invocation.
use super::*;
impl VM {
    pub(super) fn run_program(&mut self, top_level: Chunk) -> Result<(), String> {
        let proto = Rc::new(FnProto {
            name: Some("<script>".into()),
            params: vec![],
            is_async: false,
            chunk: top_level,
        });
        let local_count = proto.chunk.local_count as usize;
        self.frames.push(Frame {
            scopes: Vec::new(),
            proto,
            ip: 0,
            env: self.globals.clone(),
            locals: vec![Value::Nil; local_count],
            base: self.stack.len(),
        });
        if let Err(u) = self.execute() {
            return Err(format_unwind(u));
        }

        // Conventional entry point: if `main` exists, call it after the
        // top-level has finished populating globals.
        let has_main = self.globals.borrow().slots.contains_key("main");
        if has_main {
            let main = self.globals.borrow().get("main")?;
            if let Err(u) = self.dispatch_call(main, vec![]) {
                return Err(format_unwind(u));
            }
            if !self.frames.is_empty() {
                if let Err(u) = self.execute() {
                    return Err(format_unwind(u));
                }
            }
        }
        Ok(())
    }
}
