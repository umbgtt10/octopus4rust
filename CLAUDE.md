# octopus4rust

## Meaning

`octopus4rust` is a `cargo` subcommand that finds the **octopus** structs of a
Rust workspace: one body holding many collaborators, its arms, whose methods
write several of them at once, so that every rule joining two parts ends up in
it. It counts the arms through the records that bundle them, measures each
method's paths -- which arms each writes and reads -- and refuses a body whose
crossings, knot or arms reach a configured threshold, or rise above a recorded
baseline. With every refusal it proposes the moves that would unwind the body,
each scored before it is made.

The repository is a workspace. `core/` publishes as `octopus4rust-core`,
library `octopus4rust`: the model, the figures, the verdict, the proposals --
`no_std`, safe, free of every technology. `cli/` publishes as
`cargo-octopus4rust`: the command line, `cargo metadata`, the syn reader and the
reports. Both release together, at one version: 0.1.0 carried slices 0 to 5, 0.1.1
reads an arm lent by shared borrow as the read it is, and 0.1.2 reads two steps in
sequence on one path.

`docs/DESIGN.md` is the design, settled on 2026-12-25 -- decisions O1 to O11 --
and `docs/PLAN.md` the slices that build it, each with its tests; `docs/ADRs/`
holds the decisions and what forced them. Read them before changing anything.

## Boundary Rule

This repository is **SELF-CONTAINED**.

The LLM **SHALL NOT cross its boundaries without asking**.

That means:
- do not inspect, edit, or rely on files outside `octopus4rust/` unless the
  user explicitly asks
- do not pull assumptions from sibling repositories or crates
- do not propose cross-repository changes by default

Running the tool over another workspace reads it and never writes to it.

## Quality Gates

Every change passes both stages:

`just stage1` -- formatting, clippy over every target, the tests; cargo
built-ins only.
`just stage2` -- `cargo xtask stage2`, on serge4rust: stern4rust, grout4rust
and shuck4rust over every package, cargo-shear, cargo-octopus4rust -- the
installed release over its own code, no struct refused at its defaults, so no
baseline file -- cargo-mudball4rust -- the folder
tree as one DAG, against `mudball4rust-baseline.json` once the owner records
one -- a boundary gate holding the core to `no_std`, `forbid(unsafe_code)` and
no dependency, dry4rust against `dry4rust-baseline.json`, crap4rust and every
tier of coverage over the two published crates, twin4rust, iceberg4rust, and
cargo-deny last.

CI runs the same two commands on Linux, Windows and macOS. Every commit message
carries the two published crates' grip and braintax, written in by
`.githooks/commit-msg`: `just hooks`, once a clone.

Every release adds its entry to `CHANGELOG.md`, in Keep a Changelog's form,
and its GitHub release, at its tag, carries that entry's text.

## Strict Rules

### Test preservation

**NEVER remove a test without explicitly asking the user first.**

### Assertion integrity

**NEVER relax a test assertion without explicitly asking the user first.**

### Test first

Every change starts with a test seen failing for the reason expected.

### No ignored tests, no regression files

No `#[ignore]`. `*.proptest-regressions` files are never committed.

### What only the owner does

Merging into `main`, publishing, tagging, re-recording a baseline, settling or
changing an ADR, adding a dependency to `core`, reserving a crate name.

## User coding standards

- one object per file; a record -- public fields and derives, no behaviour --
  is a file of its own and has no test of its own
- do not use fully qualified paths; use `use` imports instead
- no re-export modules: every `use` names the module that defines the item
- integration tests only, under each crate's `tests/`, or `validation/tests/`
  when the subject is the whole tool
- no unnecessary comments in code
- no `&mut` input parameters; prefer return values (`&mut self` is allowed in
  traits and impl blocks)
- all dependencies injected through the single constructor, as traits where a
  test needs a fake
- only use `pub mod` in `mod.rs` and `lib.rs`
- one test file per source file, named `<source file name>_tests.rs`
- in `all_tests.rs`, reference test files one by one without `#[path = ...]`
- AAA (`Arrange`, `Act`, `Assert`) in tests, blank lines between the sections;
  `// Arrange & Act` or `// Act & Assert` where two merge
- the header of `docs/header.txt` on every Rust source file
- **test naming**: `<method>_<description>_<outcome>` where `<method>` is the
  function called in the Act section
