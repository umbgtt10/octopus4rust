# octopus4rust -- plan

- **Status:** Done. Slices 0 to 5 built, merged and released as 0.1.0; slice 6 done at the owner's word (2026-12-25).
- **Date:** 2026-12-25
- **Design:** [`DESIGN.md`](DESIGN.md), decisions O1 to O11 settled by the owner on 2026-12-25.

Seven slices, each on a branch of its own stacked on the one before, each gated on its own and merged by the owner.
Every test is written first and seen failing for the reason expected. The test names below follow the house's
`<method>_<description>_<outcome>`; each slice adds what its code needs beyond them, and none drops one without the
owner's word.

## Slice 0 -- the gates, the hooks, CI and the fixture's skeleton

What every later slice is gated by, built before any of the tool, on mudball4rust's pattern.

- **`xtask/`**, on serge4rust 0.3.6: `cargo xtask stage2` runs stern4rust, grout4rust and shuck4rust over every
  package, cargo-shear, cargo-mudball4rust against `mudball4rust-baseline.json`, a boundary gate holding the core to
  `no_std`, `forbid(unsafe_code)` and no dependency, dry4rust against `dry4rust-baseline.json`, crap4rust and the
  coverage gate over the two published crates, twin4rust, iceberg4rust, and cargo-deny last. `cargo xtask
  grip-braintax` writes the scores of `core/` and `cli/` into a commit message.
- **`justfile`**: `hooks`, `stage1` (format, clippy over every target, the tests), `stage2`.
- **`.githooks/commit-msg`**: the scores in every commit message, from the commit that brings it.
- **The layout:** the two published crates under `crates/`, where serge4rust's scoring finds a library's crates.
- **CI** (`.github/workflows/ci.yml`): both stages on Linux, Windows and macOS.
- **Configuration:** `stern4rust.toml` (the header), `dry4rust.toml`, an empty `dry4rust-baseline.json`, `deny.toml`.
- **`fixture/`**, a workspace of its own outside this one, and **`validation/`**, the crate that runs the built
  subcommand over it. The skeleton holds the first case, a clean body.

Tests:

- `metadata_of_the_fixture_lists_every_case_member` -- the fixture is a workspace cargo reads, its members the cases.
- `run_over_the_fixture_before_the_tool_exists_fails` -- until slice 2 the subcommand checks nothing and says so.
- `main_before_the_tool_exists_fails_saying_it_checks_nothing` -- runs the built binary, so the coverage gate measures
  its `main`.

## Slice 1 -- the core: the body model and the figures

`octopus4rust-core`, `no_std`, over hand-built bodies; nothing read from disk.

- **The model**, records: `Body` (name, file, line, arms, methods, whether it is a builder; its folder is its file's),
  `Arm` (name, the trait or struct it is typed by), `Method` (name, line, public, its receiver -- absent, borrowed,
  mutable, owned -- its paths, the body's own methods it calls, whether production code outside the body calls it, the
  hand-offs left unresolved), `MethodPath` (the arms it touches, each `Read` or `Write`).
- **`MethodMeasure`**: a method's kind -- crossing, join, pass-through, route, own -- the arms its most-writing path
  writes, its reach through the body's own calls.
- **`BodyMeasure`**: the figures of section 6 -- arms, crossings, knot, pairs, methods and public ones, joins,
  pass-throughs, routes, exposed steps, reach -- and the pairs with the methods writing both.
- **`CompositionRoot`**: a builder, or a body whose every method constructs or consumes `self`.

Tests (`crates/core/tests/measures/`), each named after the function its Act calls:

- `kind_of_a_path_writing_two_arms_is_a_crossing`
- `kind_of_a_dispatch_writing_one_arm_per_path_is_a_route`
- `kind_of_a_method_calling_two_methods_each_writing_one_arm_is_a_route`
- `kind_of_a_path_writing_one_arm_and_reading_another_is_a_join`
- `kind_of_a_method_reaching_one_arm_through_the_body_s_calls_is_a_pass_through`
- `kind_of_a_method_touching_no_arm_is_own`
- `knot_of_a_path_writing_three_arms_counts_two` / `knot_of_a_method_counts_its_most_writing_path_only`
- `written_of_a_path_writing_one_arm_twice_counts_it_once`
- `figures_of_a_body_with_no_crossing_have_a_knot_of_zero` / `figures_of_a_body_count_every_kind_of_method`
- `figures_of_a_body_count_as_exposed_steps_public_methods_only_the_body_calls`
- `pairs_of_a_body_name_the_methods_writing_both_arms` / `pairs_of_a_body_are_ranked_by_how_many_methods_write_them`
- `kinds_of_a_body_give_each_method_s_kind_in_order`
- `of_a_method_follows_the_body_s_own_calls` / `of_methods_calling_each_other_stops_at_the_loop` /
  `of_a_call_to_no_method_of_the_body_is_ignored` (the reach)
- `is_root_of_a_builder_is_true` / `is_root_of_a_body_whose_methods_construct_or_consume_self_is_true` /
  `is_root_of_a_body_with_a_method_borrowing_self_is_false` / `is_root_of_a_body_with_no_method_is_false`

Who calls a method from tests only is the reader's to tell (slice 2); the core counts an exposed step as a public method
the body calls and production code outside it does not.

## Slice 2 -- the reader and a first check

`cargo-octopus4rust`: the members from `cargo metadata`, each member's `src/` read with syn into bodies, and `check`
printing every body's figures, text or `--json`, exiting 0 -- the verdict comes in slice 3.

- **`CrateIndex`**: every struct with its fields, generics and bounds; every trait with its receivers; every `impl`
  block with its methods; which traits have an implementation holding a `Cell`, a `RefCell`, a lock or an atomic.
- **`ArmFinder`**: a struct's arms (ADR-ArmsCountThroughRecords), looking through records.
- **`PathWalker`**: a method body's paths -- split at each `match` arm and `if` branch -- through records, `let`
  aliases and destructuring; each call on an arm read or written by its receiver; the calls to the body's own methods;
  the hand-offs.
- **`HandOffFollower`**: a record or arms passed to a function or method of the same crate, followed into it; one
  outside it named unresolved.
- **`CallerIndex`**: which methods production code outside the body calls, and which only tests call.
- **The fixture's cases**: a crossing path; a dispatch; a record of arms; an aliased and a destructured record; a
  hand-off followed and one unresolved; a reader with interior mutability; a builder; an exposed step.

Tests include, for each case, `read_of_<case>_<finds what the design says>` in `crates/cli/tests/reading/`, and
`main_over_the_fixture_prints_every_body_s_figures` in `crates/cli/tests/main_tests.rs`. The slice ends with a read-only
run over the workspaces of the design's section 11, its figures recorded in the design.

As built: the per-case tests run the built binary over the fixture, as `run_over_<case>_...` in
`validation/tests/fixture_tests.rs`, beside the reader's own tests under `crates/cli/tests/reading/`. A `return` ends its
path: a guard clause's path holds what came before it and not what follows, and an `if` without an `else` adds an empty
path. The walker is two parts: `StepWalker` records each method's steps -- calls, bindings, branches, exits -- from the
syntax alone, and `StepReading` decides what each step touches, follows hand-offs and the body's own calls (O11), and
assembles the paths; a callee of one path joins the caller's run, and one of several branches it. The fixture's
`split-crossing` case is a crossing split across the body's own methods. The run over
the workspaces is recorded in the design (section 11, *By the reader*).

## Slice 3 -- the verdict

- **`Thresholds`**, each the first value refused; **`Judge`**: refusals at a threshold, and against the baseline a
  figure risen; composition roots exempt from `crossings`.
- **Configuration** (`octopus4rust.toml`): `[refuse_at]`, `[arms]`, `[scope]`, `[placement]`.
- **Baseline** (`octopus4rust-baseline.json`), `--write-baseline`.
- **Exit codes**: 0, 2, 1; text and JSON reports naming every refusal.

Tests include `judge_of_a_body_at_exactly_its_threshold_refuses_it`,
`judge_of_a_body_one_below_its_threshold_passes_it`, `judge_of_a_composition_root_ignores_its_crossings`,
`judge_of_a_recorded_body_with_a_risen_figure_refuses_it`, `judge_of_a_recorded_body_with_a_fallen_figure_passes_it`,
and the fixture's run exiting 2 with each refusal named.

As built: the core's `verdict/` holds `Thresholds`, `Figure`, `Refusal` (reached, or risen), `RecordedBody`, `Baseline`,
`Judge`, and `Recording`, which picks the bodies `--write-baseline` records. The shell reads the configuration
(in `workspace/`, through a `SettingsStore`) and the baseline (`check/baseline/`) beside the manifest; the reader takes the
configuration's scope, leaving its excluded files out and taking its `[arms]` traits as written or read; `BodyRanking`
judges each body, a body named in `composition_roots` counting as a root, and both reports draw on its ranking. The
fixture gained `at-threshold`, refused at exactly 6 crossings, and `recorded-risen`, recorded in
`fixture/octopus4rust-baseline.json` below its figures, so a run over the fixture exits 2 and the shell's own runs over it
expect 2. `[placement]` is read and kept for slice 4.

## Slice 4 -- the proposals

- **`BodyEditor`**: the edits of section 9 applied to a body's model.
- **`Proposer`**: P1 to P6 offered where section 8 offers them, each scored by applying it and measuring again, ranked
  by how far it lowers the knot.
- **`Placement`**: the files each proposal creates and their folders, within `[placement]`'s limits and the folder rule.

Tests include `propose_for_a_frequent_pair_names_a_reaction_in_the_direction_of_the_calls`,
`propose_for_an_arm_only_read_in_most_crossings_hands_it_out`, `propose_for_pass_throughs_moves_writes_onto_the_arm_and_queries_into_a_view`,
`propose_for_arms_in_two_groups_splits_the_body`, `propose_for_arms_in_one_group_says_no_split_helps`,
`place_of_more_reactions_than_a_folder_holds_groups_them_by_arm`, and the after-figures of each equal to measuring the
edited body.

As built: the core's `edits/` applies `Edit`s -- a method moved, an arm handed out, a reaction named, a body split, a
hand-off narrowed -- through `BodyEditor`, each edit applied after a split to the parts that know its names and refused
only when none does; `proposals/` holds a finder per proposal (`ReaderOffers`, `PassThroughOffers`, `ReactionOffers`,
`SplitOffers`, `NarrowingOffers`, `ExposedStepOffers`), the `Proposer` that scores and ranks them, and the `Placement`,
`FolderCount` and `LimitCheck` that place what they create. The finders' tests carry the plan's names with the method
their Act calls -- `offers_for_a_frequent_pair_name_a_reaction_in_the_direction_of_the_calls` and the rest --, the
placement's `placed_of_more_reactions_than_a_folder_holds_groups_them_by_arm`, and `propose_carries_the_figures_of_each_edited_body`
checks every after-figure against measuring the edited bodies. P5 needed the model to keep each method's hand-offs: the
reader records a `HelperCall` -- callee, arms given, arms touched -- for each hand-off it follows, and the figures gained
`wide hand-offs`, reported and never refused. The reader hands the paths of the files it read beside the bodies;
`BodyRanking` gives a refused body its pairs and its proposals placed, and both reports show them. The fixture's
`at-threshold` body is refused with a reaction in each direction and the plain negative of P4, ranked, its first
reaction's files named.

## Slice 5 -- what-if

`cargo octopus4rust what-if` with `--move-method`, `--hand-out`, `--reaction`, `--split` and `--narrow`, the figures
before and after, text and JSON, nothing written.

As built: the core's `EditTrial` groups the edits by body, finds each body -- by name, or by name and file when the
name is shared -- applies its edits through `BodyEditor` and measures it before and each part after; `TrialFailure`
names a body not found, a name shared, or the edit a body refused. The command line parses into a `Mode` -- check,
write the baseline, or what-if with its `BodyEdit`s -- through `Flag`, `EditFlag`, `EditWord` and `InvocationDraft`;
`WhatIfRun` reads the workspace through `ConfiguredRead`, which `CheckRun` now shares, and `TrialText`, `TrialJson`
and `TrialFailureText` report. The validation runs `what-if` on the fixture's `at-threshold` body with the edit of its
first proposal and finds the knot that proposal names.

## Slice 6 -- the release, the gate, adoption

At the owner's word: 0.1.0 published, `OctopusGate` in serge4rust, and each workspace adopting the tool with its
baseline.

**Done** (2026-12-25): 0.1.0 published and tagged; serge4rust 0.3.7 carries `OctopusGate`, between cargo-shear and
mudball4rust in stage 2; this repository, the platform and the other `*4rust` tools gate it. Three
workspaces record a baseline: protocol A (7 structs, led by its hub), protocol B (3) and dry4rust (1,
`CommandDispatcher`); the rest hold no struct at a threshold.
