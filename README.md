# octopus4rust

A cargo subcommand that finds the **octopus** structs of a Rust workspace: one
body with an arm in every part. Such a struct holds many collaborators and its
methods reach across them, so every rule that joins two parts ends up in it and
it grows with each one. Splitting its file does not help while the pieces still
share what it holds, and a cohesion metric does not see it, because every method
belongs to the same tangle.

It measures each struct that holds injected collaborators -- its **arms**,
counted through the records that bundle them -- and each of its methods: which
arms a method writes and reads, directly, through the struct's own methods and
through the helpers it hands the struct to. A method whose path writes two arms
is a **crossing**; the **knot** adds up, over the methods, the arms each writes
beyond the first. It breaks the build when a figure reaches a configured
threshold, or rises above a recorded baseline. And it says how to unwind it: the
arms every part only reads, to hand to each part instead; the methods that only
pass a call through, to move onto their arm; the pairs of arms written together
in many methods, each to become a reaction of its own; the groups the arms fall
into, to split the body along; and the figures each move would leave, computed
on the body's model before the move is made.

## Install

```sh
cargo install cargo-octopus4rust
```

## Use

```sh
cargo octopus4rust [--manifest-path <Cargo.toml>] [--json] [--write-baseline]
```

It reads the workspace through `cargo metadata` and every crate's sources with
syn, and never changes a file of it but the baseline, and that only when asked.
Each body refused is printed with its figures, the thresholds or records they
reach, its methods, its pairs and its proposals, each proposal with the figures
it would leave and where the files it creates would go; the last line counts
the bodies refused. `--json` prints the same report as JSON.

- **`octopus4rust-baseline.json`**, beside the manifest, records the bodies a
  workspace already holds beyond the thresholds, figure by figure.
  `--write-baseline` records the present ones. A recorded body is refused when
  any of its figures rises; a body not recorded is refused at the thresholds.
- **`octopus4rust.toml`**, beside the manifest, every key optional:

  ```toml
  [refuse_at]
  crossings = 6           # or false, to switch it off
  knot = 8

  [arms]
  written = []            # traits taken as written whatever their receivers
  read = []               # traits taken as read
  composition_roots = []  # bodies exempt from crossings, besides those recognised

  [placement]
  max_files = 20          # files a proposal may leave in one folder
  max_subfolders = 5      # subfolders a proposal may leave in one folder

  [scope]
  exclude = []            # paths from the workspace's root to leave out
  ```

  An unknown table or key is refused, saying which.

### Scoring a move before it is made

```sh
cargo octopus4rust what-if <edit>...
```

Each edit names its body, as `Body`, or as `Body@<file>` when several bodies
share the name: `--move-method Body::method` moves a method off the body,
`--hand-out Body::arm` hands an arm out to the parts that use it,
`--reaction Body::from:to` names the reaction for a pair, `--split Body --group
a,b --group c,d` splits the body along groups of arms, and `--narrow
Body::method` narrows a hand-off to the arms its helper touches. It prints each
body's figures before the edits and each part's after, and the knot before and
after; `--json` prints them as JSON. It changes no file.

### Exit codes

| code | meaning |
|---|---|
| 0 | no body refused beyond the baseline; a baseline written; a what-if run |
| 2 | a body refused: a figure at its threshold, or risen above its record |
| 1 | it could not run: a manifest, a source, the configuration, the baseline or an edit it cannot read |

The design is [`docs/DESIGN.md`](docs/DESIGN.md), with the decisions
behind it in [`docs/ADRs/`](docs/ADRs/README.md).

## Licence

MIT -- see [`LICENSE`](LICENSE).
