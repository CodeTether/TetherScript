//! Runtime call boundary: restore frames/stack even when callbacks fail.
mod execute;
use super::super::VM;
use crate::value::Value;
impl VM {
    pub(super) fn invoke_mode(
        &mut self,
        callee: &Value,
        args: &[Value],
        scheduled: bool,
    ) -> Result<Value, String> {
        let _loans = self.borrows.enter();
        let depth = self.frames.len();
        let base = self.stack.len();
        let result = self.invoke_inner(callee, args, scheduled);
        self.frames.truncate(depth);
        self.stack.truncate(base);
        result
    }
}
