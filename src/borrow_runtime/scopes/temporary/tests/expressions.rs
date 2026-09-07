//! Evaluated operands need temporary scopes; ordinary expressions do not.
use super::needs;
#[test]
fn evaluated_borrow_operands_get_a_temporary_scope() {
    for source in [
        "f(&x)",
        "f(&mut x)",
        "x.method(&x)",
        "[&x]",
        "f(&x)[0]",
        "await f(&x)",
        "f(&x)?",
        "\"value {&x}\"",
        "true && f(&x)",
    ] {
        assert!(needs(source), "{source}");
    }
}

#[test]
fn expressions_without_acquisitions_do_not_add_scope_overhead() {
    for source in [
        "1 + 2",
        "f(x)",
        "x.method()",
        "true && false",
        "\"value {x}\"",
    ] {
        assert!(!needs(source), "{source}");
    }
}
