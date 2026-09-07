//! The classifier follows evaluated operands but never shortens explicit stores.
use super::*;
use crate::{ast::Stmt, lexer::Lexer, parser::Parser};

fn needs(source: &str) -> bool {
    let program = Parser::new(Lexer::new(source).tokenize().unwrap())
        .parse_program()
        .unwrap();
    let Stmt::Expr { expr, .. } = &program.stmts[0] else {
        panic!("expected expression")
    };
    needed(expr)
}

mod contexts;
mod expressions;
mod stores;
