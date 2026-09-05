//! Preserve explicit borrow operators in bytecode rather than erasing them.
use super::*;
use crate::borrow_runtime::scopes::binding;

impl Compiler {
    pub(super) fn compile_borrow(&mut self, expr: &Expr, inner: &Expr) {
        self.compile_expr(inner);
        let name = self.intern_name(binding(inner));
        self.emit(Instr::Borrow(name, matches!(expr, Expr::BorrowMut(_))));
    }
}

// Scalars also emit the opcode; the runtime knows their Copy representation.
