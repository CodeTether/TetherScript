//! Driver-free validation, attenuation and revocation through both runtimes.
use std::rc::Rc;
use tetherscript::{
    compiler::Compiler, gpu::GpuAuthority, interp::Interpreter, lexer::Lexer, parser::Parser,
    vm::VM,
};

#[test]
fn compute_checks_inputs_and_authority_before_driver_access() {
    let source = r#"fn main() {
        assert(gpu.vector_add([], []).unwrap().len() == 0, "empty no-op")
        assert(gpu.vector_add().is_err(), "arity")
        assert(gpu.vector_add(1, []).is_err(), "list type")
        assert(gpu.vector_add([1], []).is_err(), "length mismatch")
        assert(gpu.vector_add([true], [1]).is_err(), "left numeric type")
        assert(gpu.vector_add([1], [nil]).is_err(), "right numeric type")
        let mut limits = map()
        limits.max_words = 2
        let child = gpu.narrow(limits)
        assert(child.vector_add([1], [2]).is_err(), "combined input/output budget")
        assert(child.vector_add([], []).unwrap().len() == 0, "empty narrowed no-op")
        let mut zero = map()
        zero.max_words = 0
        let grandchild = child.narrow(zero)
        assert(grandchild.vector_add([], []).unwrap().len() == 0, "zero grant")
        child.revoke()
        assert(grandchild.vector_add([], []).is_err(), "child revokes descendants")
        assert(gpu.vector_add([], []).is_ok(), "parent unaffected by child revoke")
        gpu.revoke()
        assert(gpu.vector_add([], []).is_err(), "root revocation")
    }"#;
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
