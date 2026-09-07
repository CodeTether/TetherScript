//! Explicit stores keep their loans until the surrounding scope ends.
use super::needs;
#[test]
fn stored_borrow_values_keep_their_conservative_lifetime() {
    for source in [
        "x = &y",
        "holder.item = &x",
        "f(&x, y = 1)",
        "[&x, holder[0] = &x]",
        "f(y = &x, &z)",
    ] {
        assert!(!needs(source), "{source}");
    }
}
