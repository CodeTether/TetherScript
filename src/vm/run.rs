//! Public execution boundary and unconditional loan/frame cleanup.
use super::*;

impl VM {
    /// Execute compiled source and its optional `main` with scoped loans.
    ///
    /// # Arguments
    /// * `top_level` — Bytecode produced by [`crate::compiler::Compiler`].
    ///
    /// # Returns
    /// `Ok(())` after execution and cleanup.
    ///
    /// # Errors
    /// Returns a runtime diagnostic, including explicit borrow conflicts.
    ///
    /// # Panics
    /// Hand-built bytecode that violates operand-stack, pool-index, or scope
    /// invariants can panic. Use the compiler to produce executable chunks.
    ///
    /// # Examples
    /// ```
    /// use tetherscript::{bytecode::Chunk, vm::VM};
    /// VM::new().run(Chunk::default()).unwrap();
    /// ```
    pub fn run(&mut self, top_level: Chunk) -> Result<(), String> {
        let _loans = self.borrows.enter();
        let depth = self.frames.len();
        let base = self.stack.len();
        let result = self.run_program(top_level);
        self.frames.truncate(depth);
        self.stack.truncate(base);
        result
    }
}
