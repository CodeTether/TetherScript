//! Await drives VM's owned-instruction dispatcher and the interpreter bridge.
use super::super::*;

#[test]
fn scheduled_execution_sees_the_callers_live_loan() {
    check("async fn acquire(value) { let alias = value  let held = &mut alias } fn main() { let x = [1] let held = &x let task = acquire(x) await task }", Some("`alias`"));
}

#[test]
fn scheduled_return_releases_the_callees_loan() {
    check("async fn acquire(value) { let alias = value  { let held = &mut alias; return 1 } } fn main() { let x = [1] let task = acquire(x) await task let held = &mut x }", None);
}

#[test]
fn failed_scheduled_execution_is_cleaned_up_before_runtime_reuse() {
    let setup = program("let x = [1]");
    let bad = program("async fn fail(alias) { let held = &mut alias panic(\"stop\") } fn main() { let task = fail(x) await task }");
    let good = program("fn main() { let alias = x let held = &mut alias }");
    let mut vm = VM::new();
    vm.run(Compiler::compile_program(&setup)).unwrap();
    assert!(vm.run(Compiler::compile_program(&bad)).is_err());
    vm.run(Compiler::compile_program(&good)).unwrap();
}

#[test]
fn failed_repl_snippet_releases_its_loans() {
    let mut interp = Interpreter::new();
    interp.run_repl(&program("let x = [1]")).unwrap();
    assert!(interp
        .run_repl(&program("let held = &mut x panic(\"stop\")"))
        .is_err());
    interp
        .run_repl(&program("let alias = x let next = &mut alias"))
        .unwrap();
}
