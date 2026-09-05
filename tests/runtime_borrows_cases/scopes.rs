//! Scope exit releases loans; copies and transferred owners remain usable.
use super::super::check;

#[test]
fn nested_blocks_and_loop_bodies_release_their_loans() {
    check(
        "fn main() { let x = [1] let alias = x { let held = &mut alias; } let after = &mut x }",
        None,
    );
    check("fn main() { let x = [1] let alias = x for n in [1, 2] { let held = &mut alias; } let after = &mut x }", None);
}

#[test]
fn normal_early_and_try_returns_release_callee_scopes() {
    for body in [
        "let held = &mut alias; 1",
        "{ let held = &mut alias; return 1 }",
        "{ let held = &mut alias; Err(\"stop\")? }",
    ] {
        check(&format!("fn acquire(value) {{ let alias = value {body} }} fn main() {{ let x = [1] let ignored = acquire(x) let after = &mut x }}"), None);
    }
}

#[test]
fn copy_scalars_and_ordinary_move_transfers_still_work() {
    for value in ["1", "1.5", "true", "nil"] {
        check(&format!("fn id(x) {{ x }} fn main() {{ let x = {value} let alias = id(x) let a = &mut x let b = &mut alias }}"), None);
    }
    check("fn main() { let x = [1] let y = move x let held = &mut y assert(y.len() == 1, \"destination remains live\") }", None);
}

#[test]
fn equal_but_separately_evaluated_strings_are_not_aliases() {
    check(
        "fn main() { let x = \"same\" let y = \"same\" let a = &mut x let b = &mut y }",
        None,
    );
    check("fn make() { \"same\" } fn main() { let x = make() let y = make() let a = &mut x let b = &mut y }", None);
}
