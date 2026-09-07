//! Execution-scoped explicit loans shared by an engine's synchronous calls.
//!
//! Guards pin their payloads, but do not follow values escaping their scope.
//! This is not a check on ordinary reads, writes, or implicit aliases.
mod acquire;
mod loan;
mod scope;
pub(crate) mod temporary;
#[cfg(test)]
mod tests;

use super::BorrowTracker;
pub(crate) use acquire::binding;
use loan::Loan;
pub(crate) use scope::Scope;
use std::{cell::RefCell, rc::Rc};

type Loans = Rc<RefCell<Vec<Loan>>>;

/// One engine's loan table and active execution scopes (not captured Envs).
#[derive(Clone)]
pub(crate) struct BorrowScopes {
    tracker: BorrowTracker,
    active: Rc<RefCell<Vec<Loans>>>,
}

impl Default for BorrowScopes {
    fn default() -> Self {
        Self {
            tracker: BorrowTracker::new(),
            active: Rc::new(RefCell::new(Vec::new())),
        }
    }
}

impl BorrowScopes {
    /// Enter a scope; dropping its token releases even on non-local exits.
    pub(crate) fn enter(&self) -> Scope {
        let loans = Rc::new(RefCell::new(Vec::new()));
        self.active.borrow_mut().push(loans.clone());
        Scope {
            active: self.active.clone(),
            loans,
        }
    }
}
