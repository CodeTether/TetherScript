//! Explicitly lock in this increment's limits; these are not alias-safety proofs.
use super::super::check;

#[test]
fn temporary_loans_are_conservative_until_the_enclosing_scope_exits() {
    check("fn inspect(x) { nil } fn main() { let x = [1] let alias = x inspect(&mut x) inspect(&mut alias) }", Some("`alias`"));
    check("fn inspect(x) { nil } fn main() { let x = [1] let alias = x { inspect(&mut x); } inspect(&mut alias) }", None);
}

#[test]
fn escaped_values_do_not_yet_carry_loan_provenance() {
    check(
        "fn view(value) { let x = value; &x } fn main() { let x = [1] let escaped = view(x) let other = &mut x }",
        None,
    );
    check("fn save(value, holder) { let x = value holder[0] = &x } fn main() { let x = [1] let holder = [nil] save(x, holder) let other = &mut x }", None);
    check("fn capture(value) { let x = value let held = &x fn() { held } } fn main() { let x = [1] let closure = capture(x) let other = &mut x }", None);
}

#[test]
fn methods_and_implicit_alias_writes_remain_ungated() {
    check("fn main() { let x = [1] let held = &x x.push(2) assert(x.len() == 2, \"not a mutation gate\") }", None);
}

#[test]
fn loan_of_a_container_does_not_recursively_borrow_elements() {
    check(
        "fn main() { let x = [1] let container = [x] let held = &container let other = &mut x }",
        None,
    );
}
