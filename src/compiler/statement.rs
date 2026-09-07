//! Statement compilation and discard boundaries.
use super::*;
impl Compiler {
    pub(super) fn compile_stmt(&mut self, stmt: &Stmt) {
        match stmt {
            Stmt::Let {
                name,
                mutable,
                value,
            } => {
                self.compile_expr(value);
                let idx = self.intern_name(name);
                self.emit(Instr::DefLet(idx, *mutable));
            }
            Stmt::Expr { expr, .. } => {
                self.compile_temporary(expr);
                self.emit(Instr::Pop);
            }
            Stmt::FnDecl { name, params, body } => {
                self.compile_fn_decl(name, params, body);
            }
        }
    }
}
