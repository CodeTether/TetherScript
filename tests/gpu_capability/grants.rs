//! Capability attenuation/revocation and parameter checks precede hardware access.
use std::rc::Rc;
use tetherscript::{
    compiler::Compiler, gpu::GpuAuthority, interp::Interpreter, lexer::Lexer, parser::Parser,
    vm::VM,
};

fn run(source: &str) {
    let program = Parser::new(Lexer::new(source).tokenize().unwrap())
        .parse_program()
        .unwrap();
    let mut interp = Interpreter::new();
    interp.grant("gpu", Rc::new(GpuAuthority::new(usize::MAX)));
    interp.run(&program).unwrap();
    let mut vm = VM::new();
    vm.grant("gpu", Rc::new(GpuAuthority::new(usize::MAX)));
    vm.run(Compiler::compile_program(&program)).unwrap();
}

#[test]
fn bounded_children_and_revocation_work_on_both_backends_without_a_driver() {
    run(r#"fn main() {
        let mut limits = map()
        limits.max_words = 0
        let child = gpu.narrow(limits)
        assert(child.fill(0, 7).unwrap().len() == 0, "empty readback")
        assert(child.fill(1, 7).is_err(), "payload bound precedes driver load")
        assert(gpu.fill(-1, 7).is_err(), "negative count")
        assert(gpu.fill(1, -1).is_err(), "invalid pattern")
        assert(gpu.fill(262145, 0).is_err(), "root payload bound")
        gpu.revoke()
        assert(child.fill(0, 0).is_err(), "parent revoke reaches child")
    }"#);
}

#[test]
fn unknown_methods_and_wrong_shapes_are_named() {
    run(r#"fn main() {
        assert(gpu.fill().is_err(), "arity")
        assert(gpu.info(1).is_err(), "info arity")
        assert(gpu.raw_pointer().is_err(), "no raw pointer surface")
    }"#);
}
