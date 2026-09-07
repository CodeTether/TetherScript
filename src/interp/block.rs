//! Block execution and lexical loan lifetime.
use super::*;
impl Interpreter {
    pub(super) fn exec_block(&self, block: &Block, env: &Rc<RefCell<Env>>) -> EvalResult {
        let _loans = self.borrows.enter();
        let mut last = Value::Nil;
        for (i, stmt) in block.stmts.iter().enumerate() {
            let is_last = i == block.stmts.len() - 1;
            match stmt {
                Stmt::Expr { expr, terminated } => {
                    last = if is_last && !terminated {
                        self.eval(expr, env)?
                    } else {
                        self.eval_temporary(expr, env)?;
                        Value::Nil
                    };
                }
                _ => {
                    self.exec_stmt(stmt, env)?;
                    last = Value::Nil;
                }
            }
        }
        Ok(last)
    }
}
