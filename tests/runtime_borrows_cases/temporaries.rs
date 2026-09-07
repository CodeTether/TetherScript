//! Full-expression loans expire without changing variable lookup or bindings.
use super::super::check;

#[test]
fn sequential_call_temporaries_expire_with_or_without_semicolons() {
    for separator in [";", "\n"] {
        check(&format!("fn inspect(x) {{ nil }} fn main() {{ let x = [1] let alias = x inspect(&mut x){separator} inspect(&mut alias){separator} let next = &mut x }}"), None);
    }
}

#[test]
fn all_arguments_share_one_full_expression_scope() {
    check("fn inspect(a,b) { nil } fn main() { let x = [1] let alias = x inspect(&mut x, &mut alias) }", Some("`alias`"));
}

#[test]
fn binding_loans_and_explicit_stores_are_not_shortened() {
    check("fn inspect(x) { nil } fn main() { let x = [1] let alias = x let held = &x inspect(&mut alias) }", Some("`alias`"));
    check("fn main() { let x = [1] let alias = x let holder = [nil] holder[0] = &x let denied = &mut alias }", Some("`alias`"));
}

#[test]
fn top_level_temporaries_expire_before_main() {
    check("fn inspect(x) { nil } let x = [1] let alias = x inspect(&mut x) fn main() { let next = &mut alias }", None);
}

#[test]
fn repeated_temporary_statements_do_not_create_binding_scopes() {
    check("fn inspect(x) { nil } fn main() { let x = [1] let mut count = 0 inspect(&mut x) count = count + 1 inspect(&mut x) assert(count == 1, \"same binding\") }", None);
}

#[test]
fn asynchronous_statement_borrows_expire_after_await() {
    check("async fn inspect(x) { nil } fn main() { let x = [1] let alias = x await inspect(&mut x) await inspect(&mut alias) nil }", None);
}

#[test]
fn temporary_cleanup_does_not_release_an_outer_shared_loan() {
    check("fn inspect(x) { nil } fn main() { let x = [1] let alias = x let held = &x inspect(&alias) inspect(&mut alias) }", Some("`alias`"));
}

#[test]
fn try_propagation_releases_temporary_argument_loans() {
    check("fn fail(x) { Err(\"stop\") } fn acquire(value) { let alias = value fail(&mut alias)?; } fn main() { let x = [1] let result = acquire(x) let next = &mut x }", None);
}
