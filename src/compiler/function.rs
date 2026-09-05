//! Function prototype compilation.
use super::*;
impl Compiler {
    pub(super) fn compile_fn(
        name: Option<String>,
        params: &[String],
        body: &Rc<Block>,
        is_async: bool,
    ) -> FnProto {
        let mut inner = Compiler::new();
        inner.compile_block(body);
        inner.emit(Instr::Return);

        FnProto {
            name,
            params: params.to_vec(),
            is_async,
            chunk: inner.chunk,
        }
    }
}
