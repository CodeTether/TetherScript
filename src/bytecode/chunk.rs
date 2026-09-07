//! Bytecode chunks and nested function prototypes.
//!
//! [`Chunk`] owns instructions and their constant/name pools. [`FnProto`] adds
//! call metadata and is shared by closures through `Rc`.
use super::Instr;
use crate::value::Value;
use std::rc::Rc;

/// One compiled body and the pools indexed by its instructions.
///
/// # Examples
/// ```
/// use tetherscript::bytecode::{Chunk, Instr};
/// let mut chunk = Chunk::default();
/// chunk.code.push(Instr::Nil);
/// assert_eq!(chunk.code.len(), 1);
/// ```
#[derive(Debug, Default)]
pub struct Chunk {
    pub code: Vec<Instr>,
    pub consts: Vec<Value>,
    pub names: Vec<String>,
    pub protos: Vec<Rc<FnProto>>,
    /// Reserved local-slot count for future optimized bytecode.
    /// Current compiler output keeps source variables in [`Env`](crate::value::Env)
    /// slots.
    pub local_count: u8,
}

/// Immutable code and parameter metadata used to instantiate a VM closure.
///
/// # Examples
/// ```
/// use tetherscript::bytecode::{Chunk, FnProto};
/// let prototype = FnProto {
///     name: Some("main".into()),
///     params: vec![],
///     is_async: false,
///     chunk: Chunk::default(),
/// };
/// assert_eq!(prototype.name.as_deref(), Some("main"));
/// ```
#[derive(Debug)]
pub struct FnProto {
    pub name: Option<String>,
    pub params: Vec<String>,
    pub is_async: bool,
    pub chunk: Chunk,
}
