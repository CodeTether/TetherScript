# Execution-scoped explicit borrows

tetherscript checks explicit `&value` and `&mut value` acquisitions in both the
reference interpreter and the bytecode VM. This is an incremental runtime
backstop, **not full alias safety**. The static ownership pass remains enabled.

## Supported checks

For lists, maps, strings, and bytes, the check is keyed by allocation identity,
not the variable's name. Aliases obtained from functions, list elements, or map
fields therefore share the same counter while the acquiring scope is active.

- Shared acquisition requires no active mutable loan.
- Mutable acquisition requires no active loans.
- Scalars remain Copy and need no counter.
- Operands are evaluated exactly once. Identifier diagnostics name the binding;
  computed operands are labeled `<computed expression>`.

```tether
fn identity(value) { value }
fn main() {
    let items = [1, 2]
    let alias = identity(items)
    let view = &items
    let exclusive = &mut alias // runtime conflict: `alias` is already borrowed
}
```

Run `examples/runtime_borrows.tether` for a successful scoped-borrow example.

## Lifetime and cleanup

Let-bound acquisitions remain live until their acquiring execution block or call
ends, including early `return`, propagated `?`, and runtime failure. Caller loans
remain active during synchronous calls, closure calls, and native callbacks.
Top-level binding loans remain active through automatic `main()` invocation.

Temporary full-expression scopes now apply to:

- Discarded expression statements, with or without a semicolon.
- `if` and `while` conditions, releasing before the selected body runs and before
  the next condition evaluation.
- Explicitly borrowed `for` iterables, retaining the loan through the entire loop
  and releasing it when the loop exits, including an empty loop.

Consequently, sequential `inspect(&mut items)` statements are allowed. Two
conflicting arguments within a single call are still rejected. These scopes do
not introduce variable environments or change block values. Expressions without
explicit acquisitions do not emit additional loan-scope instructions.

The interpreter and VM share the classification and loan implementation. The VM
preserves acquisitions as `Borrow` and temporary boundaries as `LoanScope`.
See `examples/borrow_temporaries.tether` for calls, conditions, and iteration.

Loan lifetime is independent of environment lifetime: retaining a closure's
environment does not keep its scope executing. Loans pin their allocation until
release, preventing allocation-address reuse, and retire inactive counter entries.

## Remaining gaps

- **Escapes are not tracked.** Returning a borrowed value, storing it into an
  outer container, or capturing it does not carry loan provenance past the
  acquiring execution scope. REPL snippets and separate `run` calls are separate
  execution boundaries, even when their bindings survive.
- **Stored and reborrowed values need provenance.** `let` initializers and
  expressions containing an explicit assignment retain conservative block
  lifetimes; for example, `let unused = inspect(&mut items)` can retain a loan
  even if the result is scalar. Tail expressions retain their existing scope.
  Multiple acquisitions within one full expression remain simultaneous. A
  callee that stores a temporary argument still does not extend its loan beyond
  the calling expression's temporary scope: escaped-loan tracking remains necessary.
- Ordinary reads, implicit aliases, mutating methods, index/field writes, moves
  through dynamically created aliases, and native payload mutation are not gated
  by these counters. A mutable loan does not yet confer a tracked reborrow right.
- Containers are checked by their own identity, not recursively. An explicit
  borrow of a list element checks that element's identity, not the outer list.
- Each runtime owns its tracker. Loans are not shared across independently
  created runtimes or carried by deferred async task arguments.

These gaps remain implementation work; successful helper or scoped-loan tests
must not be cited as evidence of complete runtime ownership enforcement.