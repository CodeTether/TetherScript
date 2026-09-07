//! Compile loop-wide iterable loans separately from each loop-body scope.
use super::*;
use crate::borrow_runtime::scopes::temporary;
impl Compiler {
    pub(super) fn compile_for(&mut self, name: &str, iter: &Expr, body: &Block) {
        let needed = temporary::needed(iter);
        self.temporary_scope(needed, true);
        self.compile_expr(iter);
        self.emit(Instr::IterInit);
        let zero = self.add_const(Value::Int(0));
        self.emit(Instr::Const(zero));
        self.emit(Instr::PushScope);

        // Keep loop variables environment-backed. `ForNext` also keeps
        // the next index on the stack, so treating that value as a
        // local binding would corrupt the loop state.
        let name_idx = self.intern_name(name);
        let loop_start = self.chunk.code.len();
        let exhausted = self.emit(Instr::ForNext(name_idx, 0));

        self.emit(Instr::PushScope);
        self.compile_block(body);
        self.emit(Instr::Pop);
        self.emit(Instr::PopScope);
        let back = loop_start as i32 - (self.chunk.code.len() + 1) as i32;
        self.emit(Instr::Jump(back));
        self.patch_jump(exhausted);
        self.emit(Instr::PopScope);
        self.emit(Instr::Nil);
        self.temporary_scope(needed, false);
    }
}
