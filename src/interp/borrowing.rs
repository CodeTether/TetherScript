//! Explicit borrow evaluation: one operand evaluation, one scoped acquisition.
use super::*;
use crate::borrow_runtime::scopes::binding;

impl Interpreter {
    pub(super) fn borrow_expr(
        &self,
        expr: &Expr,
        inner: &Expr,
        env: &Rc<RefCell<Env>>,
    ) -> EvalResult {
        let value = self.eval(inner, env)?;
        self.borrows
            .hold(value, matches!(expr, Expr::BorrowMut(_)), binding(inner))
            .map_err(Unwind::Error)
    }
}
