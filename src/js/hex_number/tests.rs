use super::super::{Lexer, TokenKind};

#[test]
fn unicode_whitespace_delimits_hexadecimal_numbers() {
    for space in ['\u{a0}', '\u{2028}', '\u{2029}'] {
        let tokens = Lexer::new(&format!("0xFF{space}+1")).tokenize().unwrap();
        assert_eq!(tokens[0].kind, TokenKind::Number(255.0));
        assert_eq!(tokens[1].kind, TokenKind::Plus);
    }
}

#[test]
fn hex_tokens_preserve_delimiters_and_locations() {
    let tokens = Lexer::new("\n  0x1000000:0XfF+0x0;").tokenize().unwrap();
    assert_eq!(tokens[0].kind, TokenKind::Number(16777216.0));
    assert_eq!((tokens[0].line, tokens[0].col), (2, 3));
    assert_eq!(tokens[1].kind, TokenKind::Colon);
    assert_eq!((tokens[1].line, tokens[1].col), (2, 12));
    assert_eq!(tokens[2].kind, TokenKind::Number(255.0));
    assert_eq!(tokens[3].kind, TokenKind::Plus);
    assert_eq!(tokens[4].kind, TokenKind::Number(0.0));
    assert_eq!(tokens[5].kind, TokenKind::Semi);
}

#[test]
fn malformed_hex_reports_literal_location() {
    for literal in [
        "0x",
        "0X;",
        "0xg",
        "0x1g",
        "0x1_0",
        "0x1$",
        "0x1n",
        "0x1é",
        "0x1\\u0061",
    ] {
        let error = Lexer::new(&format!("\n  {literal}"))
            .tokenize()
            .unwrap_err();
        assert_eq!(error, "Invalid hexadecimal number at 2:3", "{literal}");
    }
}
