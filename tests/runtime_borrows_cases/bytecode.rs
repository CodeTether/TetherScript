//! Compiler instructions retain both explicit borrow modes.
use super::super::*;
#[test]
fn compiler_keeps_explicit_borrow_instructions() {
    use tetherscript::bytecode::Instr;
    let chunk = Compiler::compile_program(&program("let items = [1] let view = &items"));
    assert!(chunk
        .code
        .iter()
        .any(|op| matches!(op, Instr::Borrow(_, false))));
    let chunk = Compiler::compile_program(&program("let items = [1] let view = &mut items"));
    assert!(chunk
        .code
        .iter()
        .any(|op| matches!(op, Instr::Borrow(_, true))));
}
