//! Shared loan acquisition and scope operations for both VM dispatch paths.
#[cfg(test)]
#[path = "borrowing/tests.rs"]
mod tests;
use super::*;

impl VM {
    pub(super) fn loan_scope(&mut self, enter: bool) {
        if enter {
            self.push_loan_scope();
        } else {
            self.pop_loan_scope();
        }
    }

    pub(super) fn borrow_top(&mut self, name: u16, mutable: bool) -> Result<(), Unwind> {
        let name = self.name(name);
        let value = self.stack.last().expect("Borrow with empty stack").clone();
        self.borrows.hold(value, mutable, &name)?;
        Ok(())
    }

    pub(super) fn push_loan_scope(&mut self) {
        self.frames
            .last_mut()
            .unwrap()
            .scopes
            .push(self.borrows.enter());
    }

    pub(super) fn pop_loan_scope(&mut self) {
        self.frames
            .last_mut()
            .unwrap()
            .scopes
            .pop()
            .expect("PopScope with no loan scope");
    }
}

// Top-level loans belong to the run boundary, not the script frame: that frame
// is gone by the time automatic main() starts. Function frames own a base scope
// and all their nested block scopes, so early returns and errors release them.
