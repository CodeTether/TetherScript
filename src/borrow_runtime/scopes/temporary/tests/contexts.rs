//! Separately executed contexts handle their own loan lifetimes.
use super::needs;
#[test]
fn nested_execution_contexts_own_their_borrows() {
    for source in [
        "fn() { &x }",
        "async fn() { &x }",
        "{ let x = &y }",
        "if f(&x) { 1 }",
        "while f(&x) {}",
        "for x in &y {}",
        "return &x",
    ] {
        assert!(!needs(source), "{source}");
    }
}
