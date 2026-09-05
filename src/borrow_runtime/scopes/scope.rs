//! Scope tokens release loans independently of captured environment lifetimes.
use super::Loans;
use std::{cell::RefCell, rc::Rc};

/// A lexical/call scope; tokens may be dropped in any order during VM cleanup.
pub(crate) struct Scope {
    pub(super) active: Rc<RefCell<Vec<Loans>>>,
    pub(super) loans: Loans,
}

impl Drop for Scope {
    fn drop(&mut self) {
        self.active
            .borrow_mut()
            .retain(|entry| !Rc::ptr_eq(entry, &self.loans));
        self.loans.borrow_mut().clear();
    }
}

// Removing by identity is deliberate: Vec<Scope> drops in declaration order,
// whereas normal block execution exits in reverse order.
