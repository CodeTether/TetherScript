//! Condition loans expire before branching; iterable loans cover the whole loop.
use super::super::check;

#[test]
fn if_condition_releases_its_temporary_before_the_body() {
    check("fn probe(x) { true } fn main() { let x = [1] let alias = x if probe(&mut x) { let next = &mut alias } }", None);
}

#[test]
fn while_conditions_release_loans_on_every_evaluation() {
    check("fn step(x,c) { c[0] = c[0] + 1 c[0] < 3 } fn main() { let x = [1] let alias = x let c = [0] while step(&mut x,c) { let next = &mut alias } assert(c[0] == 3, \"condition count\") let next = &mut x }", None);
}

#[test]
fn short_circuit_conditions_do_not_evaluate_unneeded_borrows() {
    check("fn probe(x) { true } fn main() { let x = [1] let alias = x let held = &x if false && probe(&mut alias) {} if true || probe(&mut alias) {} }", None);
}

#[test]
fn iterable_loan_is_live_during_the_body() {
    check(
        "fn main() { let x = [1] let alias = x for n in &x { let denied = &mut alias } }",
        Some("`alias`"),
    );
}

#[test]
fn iterable_loan_expires_after_nonempty_and_empty_loops() {
    for items in ["[1, 2]", "[]"] {
        check(&format!("fn main() {{ let x = {items} let alias = x for n in &x {{ n }} let next = &mut alias }}"), None);
    }
}

#[test]
fn borrowed_iterable_in_a_let_initializer_does_not_escape_the_loop() {
    check("fn main() { let x = [1] let alias = x let result = for n in &x { n } let next = &mut alias assert(result == nil, \"loop value\") }", None);
}
