//! Call-frame storage and owned execution loan scopes.
use super::*;
pub(super) struct Frame {
    pub(super) scopes: Vec<crate::borrow_runtime::scopes::Scope>,
    pub(super) proto: Rc<FnProto>,
    pub(super) ip: usize,
    pub(super) env: Rc<RefCell<Env>>,
    /// Fast local variable slots, indexed by compiler-assigned slot number.
    pub(super) locals: Vec<Value>,
    /// Operand stack height when this frame was pushed.
    ///
    /// `return` may fire from inside a `for` or `while`, whose loop state lives on
    /// the operand stack. Popping only the return value would leave that state
    /// behind, where it becomes an argument or a callee for whatever the caller
    /// evaluates next — the symptom is an unrelated "int is not callable". Recording
    /// the base lets a return discard exactly the frame's own operands.
    pub(super) base: usize,
}
