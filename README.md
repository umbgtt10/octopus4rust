# octopus4rust

A cargo subcommand that finds the **octopus** structs of a Rust workspace: one
body with an arm in every part. Such a struct holds many collaborators and its
methods reach across them, so every rule that joins two parts ends up in it and
it grows with each one. Splitting its file does not help while the pieces still
share what it holds, and a cohesion metric does not see it, because every method
belongs to the same tangle.

It will measure each struct that holds injected collaborators -- counted through
the records that bundle them -- and each of its methods: which collaborators a
method touches, directly and through the struct's own methods, and whether it
reads them or writes them. It will break the build when a figure reaches a
configured threshold, or rises above a recorded baseline. And it will say how to
unwind it: the collaborators every part uses, to hand to each part instead; the
methods that only pass a call through, to move to where they belong; the pairs
of parts that meet in many methods, each to become a rule of its own; and the
figures each move would leave, computed before the move is made.

**In development.** This release reserves the names: `cargo-octopus4rust`, the
subcommand, and `octopus4rust-core`, the library it will be built from. Neither
checks anything yet, and the subcommand fails on purpose, so no gate can take it
for a pass.

The design is [`docs/DESIGN.md`](docs/DESIGN.md), proposed, with the decisions
behind it in [`docs/ADRs/`](docs/ADRs/README.md).

## Licence

MIT -- see [`LICENSE`](LICENSE).
