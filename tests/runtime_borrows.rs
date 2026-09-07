//! Real interpreter/VM parity tests for execution-scoped explicit loans.
use tetherscript::{compiler::Compiler, interp::Interpreter, lexer::Lexer};
use tetherscript::{ownership, parser::Parser, vm::VM};
mod runtime_borrows_cases;

fn program(source: &str) -> tetherscript::ast::Program {
    Parser::new(Lexer::new(source).tokenize().unwrap())
        .parse_program()
        .unwrap()
}

fn check(source: &str, expected: Option<&str>) {
    let program = program(source);
    ownership::analyze(&program).expect("test must reach the runtime, not static rejection");
    let results = [
        ("interpreter", Interpreter::new().run(&program)),
        ("VM", VM::new().run(Compiler::compile_program(&program))),
    ];
    for (backend, result) in results {
        match expected {
            None => assert!(result.is_ok(), "{backend}: {result:?}\n{source}"),
            Some(message) => {
                let error = result.expect_err("runtime must reject the explicit borrow");
                assert!(
                    error.contains(message) && error.contains("borrow"),
                    "{backend}: {error}\n{source}"
                );
            }
        }
    }
}

#[test]
fn example_runs_on_both_backends() {
    check(include_str!("../examples/runtime_borrows.tether"), None);
    check(include_str!("../examples/borrow_temporaries.tether"), None);
}
