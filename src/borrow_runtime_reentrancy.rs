//! # Scoped borrow integration and reentrancy limits
//!
//! Both execution backends now check explicit `&`/`&mut` acquisitions through
//! `borrow_runtime::scopes`, keyed by allocation identity for lists, maps,
//! strings, and bytes. This is an incremental backstop, not full alias safety.
//!
//! ## Checked during an active execution scope
//!
//! * A caller holding `&items` conflicts with a callee, closure, or synchronously
//!   driven task explicitly acquiring `&mut alias` of the same allocation.
//! * Shared acquisitions coexist; mutable acquisitions exclude all others.
//! * Aliases obtained from list elements, map fields, and identity functions
//!   share counters, regardless of their source binding names.
//! * Early returns, propagated Results, errors, and VM budget exhaustion release
//!   their execution scopes. Caller scopes survive nested invocation cleanup.
//! * Top-level loans remain active during automatic `main()` invocation.
//!
//! ## Not yet checked
//!
//! Ordinary reads, mutating methods such as `push`, indexed/field writes,
//! native payload mutation, and moves through dynamic aliases are not gated.
//! For example, `for item in &items { items.push(item) }` is NOT rejected by
//! these counters merely because the iterable was explicitly borrowed.
//! A native callback conflicts only if the reentered script performs a
//! conflicting explicit acquisition; direct native `RefCell` access is unchecked.
//!
//! ## Escapes and conservative lifetimes
//!
//! Loans belong to execution scopes, not to captured environments. Returned
//! borrowed values, container stores, captures, deferred task arguments, and
//! values crossing REPL snippets or independent runtimes do not carry provenance.
//! Discarded expression statements and conditions now bound temporary loans.
//! Iterable loans cover the loop and end at loop exit. Repeated direct
//! `inspect(&mut items)` statements are allowed; conflicting arguments in one
//! call still fail. Binding initializers, tail expressions, and explicit stores
//! remain conservative. Mutable reborrowing and escaping temporary arguments
//! still need loan provenance.
//!
//! Heap allocations are pinned while a loan is active, and inactive table
//! entries are retired. Standalone tracker APIs that mark a heap moved are NOT
//! used by the backends: a normal move tombstones the source binding, not its
//! transferred allocation. See `docs/runtime-borrows.md` for the user-facing
//! contract and remaining work.
