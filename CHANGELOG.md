# Changelog

All notable changes to `cargo-octopus4rust` and its crates are documented here.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

---

## [0.1.2] - 2026-12-29

Two steps in sequence meet on one path. The design's section 10 says a method
stepping one arm and handing the commands to another in the same call writes
two arms on one path; the reader took, for each path, one branch of one branch
point, with every straight touch first, so two matches in a row -- or an own
call of several paths followed by another -- never met on a path, and such a
method read as a join. Figures can only rise with this release: a path it reads
is one the design already counted.

### Fixed

- **A path goes on through every branch point after the one that opened it,**
  taking a branch of each, its touches in program order. A step then a
  dispatch, two steps, or a step call over two arms each read as the crossing
  they are; a dispatch handing each case to one arm stays a route.
- **Only the widest paths are kept.** A path whose touches -- arm and access --
  all lie in another is dropped once it has exited or the other still goes on;
  it adds no arm, no pair and no write to any figure, and dropping it keeps the
  reading polynomial however many branch points follow one another. Forty
  two-way branch points in a row over three arms read at once.

### Changed

- The reaction offers and the reaction what-if read the order of first writes
  on the widest paths kept, so an order seen only on a path dropped as lying
  within another is not seen. No figure and no refusal depends on it.
- Measured on 19 workspaces before release: six bodies' figures rise and none
  falls; three of them rise above their recorded baselines, the largest knot
  from 62 to 99. A baseline recorded by 0.1.1 may need recording again, with
  its cause: the code did not change, the reading did.
- The design says how paths are read, and lists two points not in this
  release: a loop read for one turn only, and the order of first writes on
  every path. `ADR-ACrossingIsAPathWritingTwoArms` carries an amendment.

## [0.1.1] - 2026-12-28

An arm lent by shared borrow reads as the read it is. Two readings counted
writes where the code only reads, against the design's own definition -- an
arm is written by a call taking `&mut self` or `self`, read by one taking
`&self` -- so collaborators whose traits take `&self` alone were counted
written, and paths writing one arm were refused as crossings. Neither fix can
raise a figure: each turns a write into a read, or leaves it.

### Fixed

- **An unresolved hand-off lent by shared borrow no longer writes what it is
  given.** A callee outside the crate, or one the reader cannot follow, still
  counts as touching every arm it is given and is still named. But when every
  arm was lent by shared borrow, each is touched as a shared borrow touches it:
  read, unless its trait is taken as written, has an interior-mutable
  implementation in the workspace, has a supertrait from outside it, or is
  itself from outside it. Until now a read-only view built over a body's whole
  record credited each method building one with writing every arm of the
  record. A hand-off lending any arm by `&mut` or by value stays written.
- **`as_ref()` and `as_deref()` lend by shared borrow.** An arm lent as
  `self.arm.as_ref()` was taken as lent mutably; only the `&self.arm` form was
  read as shared.

### Changed

- The design's sections 4 and 5 and its decision O9 say how a shared borrow
  is read; `ADR-ACrossingIsAPathWritingTwoArms` and `ADR-ReadWithSyn` carry an
  amendment each.
- The repository's stage 2 runs the released subcommand over its own code, on
  serge4rust 0.3.7's `OctopusGate`, with no struct refused at its defaults.
  The design records the details slices 1 to 5 settled as they were built, as
  the owner approved them.

## [0.1.0] - 2026-12-25

The first release that checks: a body's arms, counted through the records that
bundle them; its methods' paths, the body's own calls and its hand-offs
followed; the crossings and the knot, refused at their thresholds or above the
baseline; the proposals P1 to P6, each scored on the body's model and placed
within the family's folder rules; the reports in text and JSON; and the
what-if. The plan meant releases along the slices; nothing was released between
them, so 0.1.0 carries slices 0 to 5, at the owner's word.

### Added

- `cargo octopus4rust [--manifest-path <Cargo.toml>] [--json]
  [--write-baseline]`: reads the workspace through `cargo metadata` and every
  crate's sources with syn, and changes no file of it but the baseline, and
  that only when asked.
- Bodies and arms: an arm is a collaborator a body holds -- a field typed by a
  trait (`Box<dyn T>`, `Rc<dyn T>`, `Arc<dyn T>`, `&dyn T`, a type parameter
  bounded by a trait) or a struct of the workspace that has behaviour and
  itself holds arms. A record's arms count for its holder, so bundling them
  hides nothing.
- Paths: each method split at every `match` arm and `if` branch; the body's
  own calls followed into the callee, so a crossing split across the body's own
  methods is still one (O11); a record or several arms handed to a function of
  the same crate followed into it, an unresolved callee named.
- Written and read from the receivers: a trait with an interior-mutable
  implementation in the workspace, or from outside it, is written whatever its
  receivers say.
- The figures: arms, crossings, knot, methods (public, exposed steps), pairs,
  reach, joins, pass-throughs, routes and wide hand-offs.
- The verdict: crossings refused at 6 and the knot at 8 by default, each value
  the first refused; composition roots exempt from crossings, not from the
  knot; `octopus4rust-baseline.json` a ratchet, a recorded body refused when
  any of its figures rises; `--write-baseline`.
- `octopus4rust.toml`: `[refuse_at]`, `[arms]` (`written`, `read`,
  `composition_roots`), `[placement]` (`max_files`, `max_subfolders`) and
  `[scope]` (`exclude`); an unknown table or key is refused.
- The proposals for each body refused, each scored before it is made and
  placed within stern4rust's folder limits: P1 hand the reader out, P2 move the
  pass-throughs, P3 name the reaction, P4 split the body, P5 narrow the
  hand-off, P6 test through the arm.
- `cargo octopus4rust what-if` with `--move-method`, `--hand-out`,
  `--reaction`, `--split` with `--group`, and `--narrow`; a body named as
  `Body` or `Body@<file>`; it changes no file and never exits 2.
- The reports in text and JSON, and exit codes 0 (nothing refused beyond the
  baseline), 2 (a body refused) and 1 (it could not run).
- `octopus4rust-core`: the model, the figures, the verdict and the
  proposals -- `no_std`, `forbid(unsafe_code)`, no dependency.

## [0.0.1] - 2026-12-25

### Added

- The names reserved: `cargo-octopus4rust` and `octopus4rust-core`. The
  subcommand checks nothing and exits 1 on purpose, so no gate takes it for a
  pass; the library carries no API.

[0.1.1]: https://github.com/umbgtt10/octopus4rust/releases/tag/v0.1.1
[0.1.0]: https://github.com/umbgtt10/octopus4rust/releases/tag/v0.1.0
[0.0.1]: https://crates.io/crates/cargo-octopus4rust/0.0.1
