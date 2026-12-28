# ADR-ReadWithSyn

## Status

- **Status:** Accepted (the owner, 2026-12-25)
- **Date:** 2026-12-25

## Context

What octopus4rust needs is in each file: a struct's fields and generics, a trait's receivers, each method's body. Which
trait a call reaches and which method of the body a call names can be resolved by a semantic index (rust-analyzer) or
read from the syntax, given the family's rules.

## Decision

Each member's `src/` is read with syn, under every `cfg`. A call on an arm resolves to the trait the arm's type names,
and its receiver to that trait's declaration in the workspace. A call `self.name(...)` resolves to the body's method of
that name. A record or arms passed to a function or a method of the same crate is followed into it, and the arms the
callee touches are credited to the caller; a callee outside the crate counts as touching everything it is given, and is
named in the report as unresolved. Macros are not expanded; their arguments are read where they parse as expressions.

## Forcing constraints / Evidence

- **The family's rules make the syntax enough.** No fully qualified paths, no re-exports, one struct per file and
  dependencies injected through the single constructor: a field's type names its trait, and the trait is declared once.
- **Speed.** mudball4rust reads a workspace with syn in seconds; an index costs a rust-analyzer load per crate, in gates
  the owner already finds slow.
- **Hand-offs are the family's style.** Under the owned-state rule a body hands its record to a helper by value and takes
  it back; not following that would leave protocol A's hub's 32 hand-off methods unmeasured.

## Rejected alternatives

- **rust-analyzer's index:** exact where the code re-exports, which the family's does not, and slow everywhere.
- **Regular expressions,** as the design's probe used: blind to paths, destructuring and nested calls.

## Amendment (0.1.1, 2026-12-28)

An unresolved hand-off -- a callee outside the crate, or one the reader cannot follow -- still counts as touching
everything it is given, but no longer as writing all of it when every arm was lent by shared borrow: each is then touched
as a shared borrow touches it. A read-only view built over a body's whole record, which the reader did not follow, had
credited every method building one with writing every arm of the record.
