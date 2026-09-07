//! Iterable loans cover iteration but do not survive loop completion.
use super::*;
use crate::borrow_runtime::scopes::temporary;
impl Interpreter {
    pub(super) fn eval_for(
        &self,
        name: &str,
        iter: &Expr,
        body: &Block,
        env: &Rc<RefCell<Env>>,
    ) -> EvalResult {
        let _loans = temporary::needed(iter).then(|| self.borrows.enter());
        let items = iterable_values(&self.eval(iter, env)?)?;
        for item in items {
            let scope = Env::child(env);
            scope.borrow_mut().define(name, item, true);
            self.exec_block(body, &scope)?;
        }
        Ok(Value::Nil)
    }
}
