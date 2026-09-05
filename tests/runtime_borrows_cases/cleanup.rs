//! Reuse the same engines and allocation after errors and VM budget exhaustion.
use super::super::*;

#[test]
fn runtime_failure_releases_loans_before_reuse() {
    for failure in ["panic(\"stop\")", "missing_function()"] {
        let setup = program("let x = [1]");
        let bad = program(&format!(
            "fn main() {{ let alias = x let held = &mut alias {failure} }}"
        ));
        let good = program("fn main() { let alias = x let held = &mut alias }");
        let mut interp = Interpreter::new();
        let mut vm = VM::new();
        interp.run(&setup).unwrap();
        vm.run(Compiler::compile_program(&setup)).unwrap();
        let left = interp.run(&bad);
        let right = vm.run(Compiler::compile_program(&bad));
        assert!(left.is_err() && right.is_err());
        interp.run(&good).unwrap();
        vm.run(Compiler::compile_program(&good)).unwrap();
    }
}

#[test]
fn instruction_budget_failure_releases_frame_and_nested_loans() {
    let mut vm = VM::new();
    vm.run(Compiler::compile_program(&program("let x = [1]")))
        .unwrap();
    vm.set_instruction_budget(Some(100));
    let bad = program("fn main() { { let held = &mut x while true { 1 } } }");
    assert!(vm
        .run(Compiler::compile_program(&bad))
        .unwrap_err()
        .contains("budget"));
    vm.set_instruction_budget(None);
    let good = program("fn main() { let alias = x let held = &mut alias }");
    vm.run(Compiler::compile_program(&good)).unwrap();
}
