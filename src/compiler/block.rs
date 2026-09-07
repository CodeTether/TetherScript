//! Block values retain their binding and tail-expression behavior.
use super::*;
impl Compiler {
    /// Compile a block as an expression: leaves exactly one value on the
    /// stack — the trailing non-terminated expression, or `Nil`.
    pub(super) fn compile_block(&mut self, block: &Block) {
        if block.stmts.is_empty() {
            self.emit(Instr::Nil);
            return;
        }
        for (i, stmt) in block.stmts.iter().enumerate() {
            let is_last = i == block.stmts.len() - 1;
            match stmt {
                Stmt::Expr { expr, terminated } => {
                    if is_last && !terminated {
                        self.compile_expr(expr);
                    } else {
                        self.compile_temporary(expr);
                        self.emit(Instr::Pop);
                        if is_last {
                            self.emit(Instr::Nil);
                        }
                    }
                }
                Stmt::Let {
                    name,
                    mutable,
                    value,
                } => {
                    self.compile_expr(value);
                    let idx = self.intern_name(name);
                    self.emit(Instr::DefLet(idx, *mutable));

                    if is_last {
                        self.emit(Instr::Nil);
                    }
                }
                Stmt::FnDecl { name, params, body } => {
                    self.compile_fn_decl(name, params, body);
                    if is_last {
                        self.emit(Instr::Nil);
                    }
                }
            }
        }
    }
}
