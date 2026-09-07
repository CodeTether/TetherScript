//! Statement bindings and discarded expression evaluation.
use super::*;
impl Interpreter {
    pub(super) fn exec_stmt(&self, stmt: &Stmt, env: &Rc<RefCell<Env>>) -> EvalResult {
        match stmt {
            Stmt::Let {
                name,
                mutable,
                value,
            } => {
                let v = self.eval(value, env)?;
                resource_transfer::define(env, name, v, *mutable)
            }
            Stmt::Expr { expr, .. } => self.eval_temporary(expr, env),
            Stmt::FnDecl { name, params, body } => {
                let func = Value::Fn(Rc::new(FnObj {
                    params: params.clone(),
                    body: body.clone(),
                    is_async: false,
                    closure: env.clone(),
                    name: Some(name.clone()),
                }));
                env.borrow_mut().define(name, func, false);
                Ok(Value::Nil)
            }
        }
    }
}
