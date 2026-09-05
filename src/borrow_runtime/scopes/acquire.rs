//! Acquisition retains the evaluated payload until its execution scope exits.
use super::{loan::Loan, BorrowScopes};
use crate::borrow_runtime::BorrowKind;
use crate::{ast::Expr, value::Value};

impl BorrowScopes {
    /// Check an explicit borrow, retaining a guard for list/map/string/bytes.
    pub(crate) fn hold(&self, value: Value, mutable: bool, name: &str) -> Result<Value, String> {
        if !matches!(
            value,
            Value::List(_) | Value::Map(_) | Value::Str(_) | Value::Bytes(_)
        ) {
            return Ok(value);
        }
        let scope = self
            .active
            .borrow()
            .last()
            .cloned()
            .ok_or_else(|| "explicit borrow outside an execution scope".to_string())?;
        let kind = if mutable {
            BorrowKind::Mutable
        } else {
            BorrowKind::Shared
        };
        let guard = self
            .tracker
            .borrow_named(&value, kind, name)
            .map_err(|error| error.to_string())?;
        if let Some(guard) = guard {
            scope.borrow_mut().push(Loan {
                guard: Some(guard),
                _value: value.clone(),
                tracker: self.tracker.clone(),
            });
        }
        Ok(value)
    }
}

/// A consistent source label for both backends, without re-evaluating operands.
pub(crate) fn binding(expr: &Expr) -> &str {
    match expr {
        Expr::Ident(name) => name,
        _ => "<computed expression>",
    }
}
