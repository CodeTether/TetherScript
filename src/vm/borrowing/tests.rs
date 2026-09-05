//! A native catches callback errors without releasing the caller's active loan.
use super::*;
use crate::{compiler::Compiler, interp::Interpreter, lexer::Lexer, parser::Parser};

fn install_recover(env: &Rc<RefCell<Env>>) {
    let native = crate::value::NativeFn {
        name: "recover".into(),
        arity: Some(1),
        func: NativeFunc::Runtime(Box::new(|runtime, args| {
            match runtime.invoke(&args[0], &[]) {
                Err(error) => Ok(Value::Str(Rc::new(error))),
                Ok(_) => Err("callback unexpectedly succeeded".into()),
            }
        })),
    };
    env.borrow_mut()
        .define("recover", Value::Native(Rc::new(native)), false);
}

#[test]
fn native_recovery_releases_callee_loans_but_preserves_caller_loans() {
    let source = r#"
        let x = [1] let outer = [2]
        fn fail() { let local = x let loan = &mut local panic("stop") }
        fn conflict() { let alias = outer let denied = &mut alias }
        fn main() {
            let held = &outer
            assert(recover(fail) == "panic: stop", "native catches panic")
            { let alias = x let fresh = &mut alias; }
            assert(recover(conflict) == "cannot mutably borrow `alias` while it is already borrowed", "caller loan retained")
        }
    "#;
    let program = Parser::new(Lexer::new(source).tokenize().unwrap())
        .parse_program()
        .unwrap();
    let mut interp = Interpreter::new();
    install_recover(&interp.globals);
    interp.run(&program).unwrap();
    let mut vm = VM::new();
    install_recover(&vm.globals);
    vm.run(Compiler::compile_program(&program)).unwrap();
}
