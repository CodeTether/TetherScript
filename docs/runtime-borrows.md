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

An explicit loan lasts until the end of its acquiring execution block or call,
including early `return`, propagated `?`, and runtime failure. A caller's loan
remains active during synchronous function calls, closure calls, and native
callbacks. Top-level loans remain active through automatic `main()` invocation.
The interpreter and VM share the same loan implementation; the VM preserves
explicit borrows as `Borrow` instructions rather than erasing them.

Loan lifetime is independent of environment lifetime: retaining a closure's
environment does not keep its scope executing. Loans pin their allocation until
release, preventing allocation-address reuse, and retire inactive counter entries.

## Remaining gaps

- **Escapes are not tracked.** Returning a borrowed value, storing it into an
  outer container, or capturing it does not carry loan provenance past the
  acquiring execution scope. REPL snippets and separate `run` calls are separate
  execution boundaries, even when their bindings survive.
- **Temporaries are conservative.** A direct call such as `inspect(&mut items)`
  retains its loan until the surrounding execution scope exits, not just until
  the call or statement ends. Repeating it in that scope conflicts. An explicit
  nested block can delimit each loan. Loop-condition and iterable acquisitions
  likewise belong to the scope in which those expressions execute.
- Ordinary reads, implicit aliases, mutating methods, index/field writes, moves
  through dynamically created aliases, and native payload mutation are not gated
  by these counters. A mutable loan does not yet confer a tracked reborrow right.
- Containers are checked by their own identity, not recursively. An explicit
  borrow of a list element checks that element's identity, not the outer list.
- Each runtime owns its tracker. Loans are not shared across independently
  created runtimes or carried by deferred async task arguments.

These gaps remain implementation work; successful helper or scoped-loan tests
must not be cited as evidence of complete runtime ownership enforcement.