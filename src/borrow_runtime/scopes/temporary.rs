//! Detect explicit acquisitions evaluated in a temporary full-expression scope.
//! Explicit stores remain conservative until stored values carry loan provenance.
use crate::ast::{BinOp, Expr, InterpPart};

pub(crate) fn needed(expr: &Expr) -> bool {
    scan(expr) == Some(true)
}

fn scan(expr: &Expr) -> Option<bool> {
    match expr {
        Expr::Borrow(inner) | Expr::BorrowMut(inner) => scan(inner).map(|_| true),
        Expr::Binary {
            op: BinOp::Assign, ..
        } => None,
        Expr::Binary { lhs, rhs, .. } => group([lhs.as_ref(), rhs.as_ref()]),
        Expr::Index { target, index } => group([target.as_ref(), index.as_ref()]),
        Expr::Call { callee, args } => group(std::iter::once(callee.as_ref()).chain(args)),
        Expr::Method { target, args, .. } => group(std::iter::once(target.as_ref()).chain(args)),
        Expr::Unary { rhs, .. }
        | Expr::Field { target: rhs, .. }
        | Expr::Move(rhs)
        | Expr::Panic(rhs)
        | Expr::Await(rhs)
        | Expr::Spawn(rhs)
        | Expr::Try(rhs) => scan(rhs),
        Expr::List(items) | Expr::Join(items) => group(items),
        Expr::StringInterp(parts) => group(parts.iter().filter_map(|part| match part {
            InterpPart::Expr(expr) => Some(expr.as_ref()),
            _ => None,
        })),
        // Blocks/conditions/loops have their own scopes; functions are not run
        // at definition time. Returns unwind their call's scopes separately.
        _ => Some(false),
    }
}

fn group<'a>(expressions: impl IntoIterator<Item = &'a Expr>) -> Option<bool> {
    let mut found = false;
    for expr in expressions {
        found |= scan(expr)?;
    }
    Some(found)
}

#[cfg(test)]
mod tests;
