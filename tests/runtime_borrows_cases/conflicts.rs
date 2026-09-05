//! Aliases static name-based analysis cannot connect must share runtime counters.
use super::super::check;

#[test]
fn dynamic_aliases_reject_all_exclusive_conflict_orders() {
    for setup in [
        "let alias = identity(items)",
        "let holder = [items] let alias = holder[0]",
        "let holder = map() holder.item = items let alias = holder.item",
    ] {
        for (first, second) in [("&", "&mut"), ("&mut", "&"), ("&mut", "&mut")] {
            let source = format!("fn identity(x) {{ x }} fn main() {{ let items = [1] {setup} let a = {first} items let b = {second} alias }}");
            check(&source, Some("`alias`"));
        }
    }
}

#[test]
fn every_supported_heap_payload_uses_identity() {
    for value in ["[1]", "map()", "\"text\"", "b\"bytes\""] {
        check(&format!("fn id(x) {{ x }} fn main() {{ let items = {value} let alias = id(items) let a = &items let b = &mut alias }}"), Some("`alias`"));
        check(&format!("fn id(x) {{ x }} fn main() {{ let items = {value} let alias = id(items) let a = &items let b = &alias }}"), None);
    }
}

#[test]
fn computed_operands_are_evaluated_once_and_labeled_consistently() {
    check("fn once(count, x) { count[0] = count[0] + 1 x } fn main() { let count = [0] let x = [1] let a = &once(count, x) assert(count[0] == 1, \"once\") let alias = x let b = &mut alias }", Some("`alias`"));
    check(
        "fn main() { let x = [1] let a = &x let holder = [x] let b = &mut holder[0] }",
        Some("`<computed expression>`"),
    );
}

#[test]
fn caller_loans_survive_callee_and_closure_calls() {
    check(
        "fn acquire(value) { let alias = value  let b = &mut alias } fn main() { let x = [1] let a = &x acquire(x) }",
        Some("`alias`"),
    );
    check("fn main() { let x = [1] let alias = x let acquire = fn() { let b = &mut alias } let a = &x acquire() }", Some("`alias`"));
}

#[test]
fn top_level_loans_remain_live_during_main() {
    check(
        "let x = [1] let alias = x let held = &x fn main() { let b = &mut alias }",
        Some("`alias`"),
    );
}
