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
                    let v = self.eval(expr, env)?;
                    if is_last && !terminated {
                        last = v;
                    } else {
                        last = Value::Nil;
                    }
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
