//! A loan pins its allocation and retires only inactive table entries.
use crate::{
    borrow_runtime::{BorrowGuard, BorrowTracker},
    value::Value,
};

pub(super) struct Loan {
    pub(super) guard: Option<BorrowGuard>,
    pub(super) _value: Value,
    pub(super) tracker: BorrowTracker,
}

impl Drop for Loan {
    fn drop(&mut self) {
        if let Some(guard) = self.guard.take() {
            let id = guard.heap_id();
            drop(guard);
            self.tracker.with_table(|table| {
                if table.state(id).is_some_and(|state| !state.is_borrowed()) {
                    table.forget(id);
                }
            });
        }
        // _value remains alive until after guard release and table retirement.
    }
}
