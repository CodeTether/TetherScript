//! Interrupted temporary markers must never poison a reused runtime.
use super::super::*;

#[test]
fn vm_budget_interrupts_at_any_instruction_release_temporary_loans() {
    let mut vm = VM::new();
    vm.run(Compiler::compile_program(&program("let x = [1]")))
        .unwrap();
    let work = program("fn inspect(x) { nil } fn main() { inspect(&mut x); }");
    let recovery = program("fn main() { let alias = x let held = &mut alias }");
    for budget in 0..25 {
        vm.set_instruction_budget(Some(budget));
        if let Err(error) = vm.run(Compiler::compile_program(&work)) {
            assert!(error.contains("budget"), "{error}");
        }
        vm.set_instruction_budget(None);
        vm.run(Compiler::compile_program(&recovery)).unwrap();
    }
}

#[test]
fn temporary_argument_failures_release_their_scopes() {
    for source in [
        "fn fail(value) { panic(\"stop\") } fn main() { fail(&mut x); }",
        "async fn fail(value) { panic(\"stop\") } fn main() { await fail(&mut x); }",
    ] {
        let mut interp = Interpreter::new();
        let mut vm = VM::new();
        let setup = program("let x = [1]");
        interp.run(&setup).unwrap();
        vm.run(Compiler::compile_program(&setup)).unwrap();
        assert!(interp.run(&program(source)).is_err());
        assert!(vm.run(Compiler::compile_program(&program(source))).is_err());
        let recovery = program("fn main() { let alias = x let next = &mut alias }");
        interp.run(&recovery).unwrap();
        vm.run(Compiler::compile_program(&recovery)).unwrap();
    }
}
