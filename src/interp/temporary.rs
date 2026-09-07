//! Full-expression loan scopes do not create a variable environment.
use super::*;
use crate::borrow_runtime::scopes::temporary;

impl Interpreter {
    pub(super) fn eval_temporary(&self, expr: &Expr, env: &Rc<RefCell<Env>>) -> EvalResult {
        let _loans = temporary::needed(expr).then(|| self.borrows.enter());
        self.eval(expr, env)
    }

    pub(super) fn condition(&self, expr: &Expr, env: &Rc<RefCell<Env>>) -> Result<bool, Unwind> {
        // The result is consumed as a boolean; no borrowed payload is retained.
        self.eval_temporary(expr, env).map(|value| value.truthy())
    }
}
