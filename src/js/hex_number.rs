//! Hexadecimal numeric tokens for the JavaScript lexer.
//! `lex` consumes a hexadecimal prefix and digits, leaving delimiters untouched.

use super::Lexer;

#[cfg(test)]
mod tests;
mod value;

pub(super) fn lex(lexer: &mut Lexer, first: char) -> Result<Option<f64>, String> {
    if first != '0' || !matches!(lexer.peek(), Some('x' | 'X')) {
        return Ok(None);
    }
    let (line, col) = (lexer.line, lexer.col - 1);
    lexer.advance();
    let start = lexer.pos;
    while matches!(lexer.peek(), Some(c) if c.is_ascii_hexdigit()) {
        lexer.advance();
    }
    if lexer.pos == start
        || matches!(lexer.peek(), Some(c) if c.is_alphanumeric() || c == '_' || c == '$' || c == '\\' || (!c.is_ascii() && !c.is_whitespace()))
    {
        return Err(format!("Invalid hexadecimal number at {line}:{col}"));
    }
    Ok(Some(value::parse(&lexer.chars[start..lexer.pos])))
}
