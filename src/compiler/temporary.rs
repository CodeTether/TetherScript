//! Temporary loan markers around full expressions, not variable scopes.
use super::*;
use crate::borrow_runtime::scopes::temporary;

impl Compiler {
    pub(super) fn compile_temporary(&mut self, expr: &Expr) {
        let needed = temporary::needed(expr);
        self.temporary_scope(needed, true);
        self.compile_expr(expr);
        self.temporary_scope(needed, false);
    }

    pub(super) fn temporary_scope(&mut self, needed: bool, enter: bool) {
        if needed {
            self.emit(Instr::LoanScope(enter));
        }
    }
}

// Never substitute PushScope/PopScope here: those also change name lookup and
// could redirect assignments or captures to a new environment.
