//! Compiler instructions retain both explicit borrow modes.

#[test]
fn temporary_markers_are_emitted_only_for_eligible_expressions() {
    use tetherscript::bytecode::Instr;
    for (source, expected) in [
        ("f(&x); f(&mut x);", vec![true, false, true, false]),
        ("f(x); 1 + 2;", vec![]),
        ("let held = &x", vec![]),
        ("holder[0] = &x", vec![]),
    ] {
        let chunk = Compiler::compile_program(&program(source));
        let actual = chunk
            .code
            .iter()
            .filter_map(|instruction| match instruction {
                Instr::LoanScope(enter) => Some(*enter),
                _ => None,
            })
            .collect::<Vec<_>>();
        assert_eq!(actual, expected, "{source}");
    }
}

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
