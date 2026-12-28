# octopus4rust -- design

- **Status:** Settled. Section 3 is the owner's; decisions O1 to O11 (section 15) were settled by the owner on
  2026-12-25, as recommended. [`PLAN.md`](PLAN.md) builds it.
- **Date:** 2026-12-25

## 1. What it guards against

An **octopus**: one struct -- the **body** -- holding many collaborators -- its **arms** -- whose methods reach across
them. Every rule that joins two parts of a program ends up in it, so it grows with each rule, and every change to any
part passes through it.

It forms where a program is composed of parts that must react to each other: a protocol made of sub-protocols, a node
made of services, a deployment made of ports. The parts can be clean; the octopus is where they meet. The two largest
the family has, measured by the probe of section 11:

| | protocol A's hub | protocol B's hub |
|---|---|---|
| arms | 8, bundled in one record | 10, in two |
| methods (public) | 117 (105) | 70 (59) |
| methods writing two arms or more | 30 | 15 |
| knot (section 6) | 36 | 25 |

Splitting its file does not unwind it. The family refuses the cheap split -- several structs each holding a `&mut` of
one shared record -- since grout4rust 0.3.0's owned-state rule, and rightly: the pieces would still share everything the
body held, scattered over more files. An octopus is unwound only by a change of design, and nothing measures how far a
body is from one, or says where to start.

## 2. Why nothing else catches it

- **The compiler** accepts any number of fields and any method body.
- **Cohesion metrics** -- LCOM (Chidamber and Kemerer, 1994), LCOM4 (Hitz and Montazeri, 1995), TCC (Bieman and Kang,
  1995) -- count the groups of methods that share no field. They find a class that is two classes glued together. An
  octopus is one group: every method belongs to the same tangle, so LCOM4 gives it 1, the best score. A probe of
  protocol A's hub found one group of 116 methods.
- **God Class detection** (Marinescu, 2004; Lanza and Marinescu, 2006) combines size, complexity and cohesion under
  thresholds. It flags a large class without saying how to cut it, and its cohesion half is blind to an octopus.
- **Extract Class tools** -- JDeodorant (Fokaefs, Tsantalis, Stroulia and Chatzigeorgiou, 2012), ARIES (Bavota, De
  Lucia, Marcus and Oliveto, 2012 and 2014) -- cluster a class's members and offer the clusters as new classes. They
  find seams where members fall apart; an octopus has none to find. Both are for Java.
- **The family's gates.** stern4rust, grout4rust and shuck4rust judge items and files one at a time; crap4rust a
  function's complexity against its coverage; iceberg4rust a file's private risk; deadwood4rust the code nothing calls;
  mudball4rust the imports between files, counting a file as its functions, so it shows that a hub weighs a lot but not
  where it could be cut -- its open point M11, which this tool answers.

## 3. Settled by the owner

On 2026-12-25 the owner asked for:

- the automatic detection of these hubs, or a measure of this kind of complexity;
- the build broken as soon as a configurable threshold is reached or crossed;
- and then inputs, suggestions, figures and proposals to unwind the knot.

A new tool or an augmentation of the existing ones were both open. A new tool, because what it reads -- a struct's
fields, its methods' bodies, the receivers of the traits they call -- is another graph from mudball4rust's imports, and
grout4rust's verdicts are per item and yes or no, with neither figures nor proposals. The owner chose the name and had
`cargo-octopus4rust` and `octopus4rust-core` reserved at 0.0.1 the same day.

Asked whether the tool fits the family, the owner found that it does for the most part. Four frictions were folded in
the same day: `arms` is reported and never refused (section 7); a proposal's files keep to stern4rust's folder limits
and mudball4rust's folder rule (section 8); the code nothing calls is left to deadwood4rust (section 12); and the cost
of the shape the tool steers toward is stated (section 10). On that cost, the owner's word: within reason, better code
quality justifies a slight loss of performance in the long run.

## 4. The words

| word | meaning |
|---|---|
| **body** | a struct holding at least one arm: the unit judged |
| **arm** | a collaborator the body holds: a field typed by a trait -- `Box<dyn T>`, `Rc<dyn T>`, `Arc<dyn T>`, `&dyn T`, a type parameter bounded by a trait -- or a struct of the workspace that has behaviour and itself holds arms |
| **record** | a struct of public fields and derives, with no behaviour. An arm in a record counts for itself: a record bundling eight arms gives its holder eight, not one. A record is never judged itself |
| **state** | every other field: data the body owns |
| **written, read** | an arm is written by a call taking `&mut self` or `self`, read by one taking `&self`. A trait whose implementations in the workspace hold a `Cell`, a `RefCell`, a lock or an atomic is written whatever its receivers say; a trait from outside the workspace is taken as written. An arm lent by shared borrow -- `&x`, `x.as_ref()`, `x.as_deref()` -- can be called only through `&self`: it is read, unless its trait is written whatever its receivers, as above, or comes from outside the workspace |
| **path** | a straight run through a method's body. Each arm of a `match` and each branch of an `if` begins a path of its own; a call to the body's own method, or a hand-off followed, takes in the callee's run -- joined to the path when the callee has one path, a branch for each of its paths when it has several |
| **crossing** | a path writing two arms or more |
| **join** | a path touching two arms or more and writing at most one: a query combining several, or one write and its notifications |
| **pass-through** | a method whose whole reach, through the body's own methods, is one arm |
| **route** | a method none of whose paths touches more than one arm while it reaches two or more: a dispatch handing each case to one arm, directly or through the body's own methods |
| **exposed step** | a public method the body itself calls and no production code outside the body calls: public only so that tests can reach it |
| **composition root** | a body whose job is to assemble arms: a builder -- a `build(self)` returning another type, as grout4rust recognises one -- or a body whose every method is a constructor or consumes `self` |

## 5. What it reads

With syn, from each member's `src/`, under every `cfg`, as mudball4rust reads
([ADR-ReadWithSyn](ADRs/ADR-ReadWithSyn.md)):

- every struct's fields, generics and bounds; every trait's methods and receivers; every `impl` block, inherent and of a
  trait, with each method's body;
- in each method: the paths from `self` to an arm -- through records, `let` aliases and destructuring -- and each call
  made on an arm, split into paths at every `match` arm and `if` branch; the calls to the body's own methods, each
  followed into the callee as a hand-off is, so that a crossing split across the body's own methods is still one (O11);
  a path goes on through every branch point after the one that opened it, taking a branch of each, so that two steps
  in sequence meet on it; and only the widest paths are kept -- a path whose touches all lie in another adds no arm, no
  pair and no write to any figure, and dropping it keeps the reading polynomial however many branch points follow one
  another;
- **hand-offs:** a record, or several arms, passed to a function or a method of the same crate is followed into it, and
  the method is credited with the arms the callee touches. A callee outside the crate, or one the reader cannot follow,
  counts as touching everything it is given, and the report names it as unresolved: it writes what it is given, unless
  every arm was lent by shared borrow, when each is touched as a shared borrow touches it (section 4). Each hand-off followed is recorded on the method that
  makes it -- the callee, the arms given and the arms its run touches -- so that P5 can name what a helper is given and
  never uses; one made inside a callee stays with the callee.

Macros are not expanded; their arguments are read as expressions where they parse as such. The tests under `tests/`
are never judged -- a test double may hold many arms -- and are read only to find who calls what, for the exposed steps.

## 6. The figures

Per body:

| figure | what it counts |
|---|---|
| `arms` | the arms, counted through records; reported, never refused |
| `crossings` | the methods with at least one crossing path |
| `knot` | over every method, the arms its most-writing path writes beyond the first, added up |
| `pairs` | the distinct pairs of arms written on one path |
| `methods` | the methods, inherent and of traits; how many are public |
| `joins`, `pass-throughs`, `routes`, `exposed steps` | the other kinds of method, counted |
| `reach` | the most arms one method reaches through the body's own calls |
| `wide hand-offs` | the hand-offs followed that give a helper arms its run never touches: what P5 narrows |

The knot is the figure a change must not raise. It is zero in the shape of section 10 however many arms and rules a
body has, and grows by one for each arm a method writes beyond its first. A crossing in a method the body calls counts
again in each method that calls it, since each carries it on a path: unwinding it at its source clears it from every
caller at once. The workspace's figure is the sum of its
bodies' knots, reported for the trend.

## 7. The verdict

([ADR-RefusedWhenReached](ADRs/ADR-RefusedWhenReached.md))

- **Thresholds.** A body is refused when a figure **reaches or crosses** its threshold: the threshold is the first value
  refused. Defaults, from section 11: `crossings = 6` and `knot = 8`. Each is set in `octopus4rust.toml`, or switched
  off.
- **Arms are never refused.** The family injects every dependency through the single constructor, and a coordinator of
  ten parts holds ten arms; what tangles them is writing two on one path, which `crossings` and `knot` count. `arms` is
  reported.
- **Composition roots** are exempt from `crossings`: assembling arms is their job. Their knot still counts.
- **Baseline.** The bodies refused when a workspace adopts the tool are recorded in `octopus4rust-baseline.json`, figure
  by figure. A recorded body is refused when any of its figures rises; a body not recorded is refused at the
  thresholds. A figure is re-recorded only lower, at the owner's word, as mudball4rust's are.
- **Exit codes**, the family's: 0 when no body is refused, 2 when one is, 1 when the tool cannot run.

## 8. What it gives when a body is refused

([ADR-EveryRefusalProposesAMove](ADRs/ADR-EveryRefusalProposesAMove.md))

For each refused body, the report gives:

1. its figures, against the thresholds or the baseline;
2. its methods, each with its kind, the arms it writes and reads, its reach and its `file:line`;
3. its pairs, the most frequent first, each with the methods that write both;
4. **proposals**, ranked by how far each lowers the knot. Each states the figures it would leave -- computed by applying
   the move to the body's model, never estimated -- the methods it moves, and whether it is a mechanical move or needs a
   decision of design.

| | proposal | offered when | the move |
|---|---|---|---|
| P1 | **hand the reader out** | an arm only ever read, met in most of the body's crossings: an observer, a clock | each arm that needs it receives it at construction; the body stops holding it |
| P2 | **move the pass-throughs** | methods reaching one arm | a method writing the arm onto the arm; a query into a read-only view of the body, holding shared borrows only |
| P3 | **name the reaction** | a pair written together in many methods | one reaction per pair and direction: the arm stepped first returns a fact, a reaction -- a struct holding no arm -- turns it into commands for the other, and the body dispatches them. The direction is read from the order of the calls on each path |
| P4 | **split the body** | its arms fall into groups rarely written together | one body per group, the pairs between groups as reactions; or the plain negative: one group, and no split would help |
| P5 | **narrow the hand-off** | a record handed whole to helpers that touch a few of its arms | each helper takes only the arms it touches |
| P6 | **test through the arm** | exposed steps | once P2 has moved a step onto its arm, its tests reach it there |

**Where a proposal puts what it creates.** Each proposal names the files it creates and their folders, so that making
it never trades this gate's refusal for another's. It keeps to stern4rust's limits -- at most 20 files and 5 subfolders
in a folder, the defaults of `[placement]` (section 13) -- and to mudball4rust's folder rule: new files go beside the
body or in folders beside its own, never in a subfolder that would import the body's files; the facts and commands that
reactions exchange get a folder of their own, beside the reactions'; and reactions are grouped by the arm they listen
to, a folder per arm once there are more than fit in one. octopus4rust encodes both rules itself and depends on neither
tool.

What it would print, for a body like protocol A's hub at the default thresholds -- the figures are the probe's, the
proposals' after-figures illustrate the form that slice 3 computes:

```
octopus4rust: 3 bodies refused (a first run, with no baseline)

node/src/hub.rs:24  Hub  refused
  arms      8   (through HubParts)
  crossings 30  >= 6
  knot      36  >= 8
  methods   117 (105 public, 76 exposed steps)   pairs 8   reach 8
  written together
    consensus + discovery   12 methods   hub.rs:412 hub.rs:588 ...
    consensus + security     7 methods   hub.rs:301 ...
  proposals, knot after
    P3  reaction consensus -> discovery, 12 methods   knot 36 -> 24   design
    P2  17 pass-throughs onto their arms              methods 117 -> 100   mechanical
    P1  hand the observer to 6 arms                   arms 8 -> 7   mechanical
```

`--json` gives the same, for a coding agent.

As built (slice 4), approved by the owner on 2026-12-25: the text gives a refused body's pairs, each with the methods writing both, and its proposals, five
of each at most and a line counting the rest; a pair names its methods rather than their `file:line`, since a method's
model holds its line and not its file, which an `impl` block elsewhere would make wrong. The JSON gives every one, and
the methods besides, each with its kind, the arms it writes and reads, its reach and its line. Each proposal states the
knot before and after and the figures of every body it leaves, computed by applying its edits to the model; proposals
are ranked by how far they lower the knot, then by their number. A proposal moving a method onto an arm, handing an arm
out, narrowing a hand-off or testing through an arm creates no file; P5 leaves the knot as it was and lowers `wide
hand-offs`. Placement, as built: a reaction is `<from>_to_<to>.rs` in a `reactions/` folder beside the body, its fact
`<from>_fact.rs` and its command `<to>_command.rs` in a `facts_and_commands/` folder beside it, a fact or command already
there reused; once `reactions/` holds as many files as `[placement]` allows, a new reaction goes into a folder named
after the arm it listens to. A view is `<stem>_view.rs` beside the body, a split's parts `<stem>_<first arm>.rs` beside
it, the arm named by its field. Every folder a proposal's files would touch is counted from the source files read; a
proposal that would pass a limit is still offered and says so, rather than placed somewhere the rules never named.

## 9. What-if

`cargo octopus4rust what-if <edit>...` applies edits to the model and prints the figures before and after, writing
nothing:

- `--move-method Body::method`
- `--hand-out Body::arm`
- `--reaction Body::from:to`
- `--split Body --group <arm>,<arm>,... --group <arm>,...`
- `--narrow Body::method`

The loop a coding agent runs: the gate refuses a body, the JSON names the proposals, the agent tries one with
`what-if`, makes it, and the gate runs again.

As built (slice 5), approved by the owner on 2026-12-25: every edit names its body, so an arm or a method of one body is never taken for another's --
`--move-method Body::method`, `--hand-out Body::arm`, `--reaction Body::from:to`, `--split Body` followed by one
`--group <arm>,<arm>,...` for each part, `--narrow Body::method`. `--move-method` takes no `--to`: where the method
goes does not change the body's figures, and the proposal's design says where. A name several bodies share is written
`Body@<file>`, the file as the check reports it; the name alone then fails, listing the files. A body's edits apply in
the order given, and the bodies come out in the order first named. Each shows its edits, its figures before and the
figures of each part after -- arms, crossings, knot, pairs, methods and reach in text, every figure in `--json` -- and
the last line sums the knot before and after. `what-if` reads `octopus4rust.toml` for what to read, reads no
baseline, judges nothing and writes nothing: it exits 0, or 1 when an argument is wrong or an edit names a body, a
method or an arm the workspace lacks; never 2. The edits are the proposals' own, so an edit list from `--json` is an
argument list for `what-if`.

## 10. The shape it steers toward

The literature on composing protocols from parts answers the octopus with composition by events, not by a body that
calls everything: micro-protocols as event handlers bound by a runtime (Coyote: Bhatti, Hiltunen, Schlichting and Chiu,
1998, and its successor Cactus); components that share no state and meet only through typed ports (Kompics: Arad,
Dowling and Haridi, 2012); I/O automata composed by shared actions (Lynch and Tuttle). In business software the same
answer is the decider (Chassaing, 2021) -- decide a command against the state into events, evolve the state by each
event -- with a process manager turning one part's events into another's commands (Hohpe and Woolf, 2003).

Under the family's rules:

- each arm owns its state, and its step returns facts, an owned value;
- each reaction is a struct holding no arm: facts in, commands out, tested alone;
- the body routes: it hands an input to one arm, the facts to the reactions, and each command to its arm -- one `match`
  arm per arm.

Every path then writes one arm, the dispatch's cases being paths of their own, so the knot is zero however many arms
and rules there are, and each rule between two parts is a named struct. That holds when an input's commands leave the
call that stepped it: the body returns them, and each comes back as an input of its own. A method that steps one arm
and hands the commands to others in the same call writes two arms on one path, a knot of one for that method. A body may hold any number of arms; it may not
write two of them on one path ([ADR-ACrossingIsAPathWritingTwoArms](ADRs/ADR-ACrossingIsAPathWritingTwoArms.md)).

The literature names two costs. The order of effects within one event becomes the order of the reactions and the
commands, and must be explicit: Cactus orders its handlers. And composition adds work per event: Ensemble removed its
layering's cost by fusing the common paths into one. A workspace with instruction budgets will see the second there,
and re-records them with the move named as the cause. On a target without `std`, the facts and commands travel in
collections whose capacity is configuration, never a limit coded in. The owner's word on the trade (section 3): within
reason, better code quality justifies a slight loss of performance in the long run.

## 11. Measured

By a probe approximating section 5 with regular expressions -- method by method, with no paths, and hand-offs not
followed but counted both ways -- over the family's platform workspace, its two protocol workspaces, a simulator, two
bookkeepers and five tools (2026-12-25). A crossing here is a method writing two arms.

| | structs holding arms | knot 0 | 1-2 | 3-5 | 6-7 | 8 or more |
|---|---|---|---|---|---|---|
| platform | 88 | 71 | 14 | 2 | 0 | 1 |
| protocol A | 135 | 113 | 14 | 4 | 1 | 3 |
| protocol B | 76 | 66 | 7 | 0 | 1 | 2 |
| simulator | 22 | 19 | 1 | 2 | 0 | 0 |
| faction, cartel | 56 | 49 | 7 | 0 | 0 | 0 |
| stern4rust, dry4rust, mudball4rust, ripe4rust, serge4rust | 78 | 70 | 7 | 0 | 1 | 0 |
| **all** | **455** | **388** | **50** | **8** | **3** | **6** |

The six at 8 or more:

| body | arms | crossings | knot |
|---|---|---|---|
| protocol A's hub | 8 | 30 | 36 |
| protocol B's hub | 10 | 15 | 25 |
| the platform's cluster deployment model | 13 | 11 | 22 |
| protocol A's record of dependencies, a composition root | 14 | 1 | 12 |
| protocol B's node | 7 | 5 | 9 |
| protocol A's process harness | 3 | 8 | 8 |

The defaults follow. At `knot = 8` and `crossings = 6`, 6 of the 455 structs are refused: five bodies that coordinate
other parts, and a composition root, which section 7 exempts from `crossings` but not from its knot. Everything else
measured stays clear, with room to grow. Ten arms or more would have caught 8 structs: four records, never judged
themselves; a builder and a record of dependencies; and two of the hubs, which the knot refuses anyway -- nothing that
refusing `arms` would add. The probe's figures are bounds, not the tool's: paths will lower the
crossings of a body that dispatches, and followed hand-offs will raise those of one that hands its record to helpers
-- protocol A's hub hands it whole in 32 methods, and one of protocol A's components in 93. Slice 1 measures again with
the real reader before the defaults are fixed.

Of protocol A's hub's 105 public methods, 23 are called by production code outside the hub, 76 by the hub itself and
otherwise only by tests, 5 only by tests and 1 by nothing: 76 exposed steps, public because the family forbids
`pub(crate)` and keeps its tests under `tests/`. The one nothing calls is deadwood4rust's to find.

### By the reader

Slice 2's reader over the same workspaces (2026-12-25): paths split, hand-offs and the body's own calls followed as
section 5 says, each workspace read in under half a second. A body here is a struct holding an arm and having
behaviour; records are not counted.

| | bodies | knot 0 | 1-2 | 3-5 | 6-7 | 8 or more | crossings 6 or more | composition roots |
|---|---|---|---|---|---|---|---|---|
| platform | 91 | 83 | 7 | 1 | 0 | 0 | 0 | 1 |
| protocol A | 135 | 119 | 5 | 4 | 1 | 6 | 5 | 9 |
| protocol B | 68 | 60 | 3 | 1 | 1 | 3 | 3 | 1 |
| simulator | 25 | 21 | 2 | 1 | 0 | 1 | 1 | 3 |
| faction, cartel | 70 | 54 | 7 | 4 | 2 | 3 | 1 | 4 |
| stern4rust, dry4rust, mudball4rust, ripe4rust, serge4rust | 76 | 71 | 3 | 1 | 0 | 1 | 0 | 0 |
| **all** | **465** | **408** | **27** | **12** | **4** | **14** | **10** | **18** |

At the defaults, 15 of the 465 are refused:

| body | arms | crossings | knot |
|---|---|---|---|
| protocol B's hub | 10 | 40 | 137 |
| protocol A's hub | 8 | 65 | 112 |
| protocol A's consensus | 7 | 24 | 67 |
| protocol B's node | 8 | 8 | 16 |
| faction's protocol | 3 | 16 | 16 |
| protocol A's process harness | 3 | 14 | 14 |
| protocol A's node | 7 | 5 | 13 |
| protocol B's simulated cluster | 3 | 12 | 13 |
| protocol A's malicious node | 4 | 9 | 12 |
| a recipe of faction's system tests | 3 | 5 | 10 |
| protocol A's event source | 3 | 4 | 8 |
| the simulator's protocol B page | 3 | 8 | 8 |
| a state of faction's | 4 | 3 | 8 |
| dry4rust's command dispatcher | 6 | 2 | 8 |
| protocol A's recovery host | 4 | 6 | 6 |

Paths lowered the figures the probe could only bound: the platform's cluster deployment model falls from a knot of 22 to
2, and protocol A's record of dependencies is a record, never judged. The highest composition root, protocol B's node
builder, has a knot of 7.

The body's own calls raised them. A first run, own calls counting toward `reach` alone as section 5 first had it,
refused four bodies and put protocol A's hub at a knot of 7: its message handler writes two arms itself and hands the
rest to its own methods -- one notes the sender with discovery, one joins, one probes, one dispatches to consensus --
and any crossing passed for a route once each of its writes moved into a method of its own. Followed, the handler
writes four arms on one path, and the hub's knot is 112 (O11). Counting the knot over entry methods alone -- those no
other method of the body calls -- would count each crossing once, but put the hub at 3, everything it does funnelling
through the one handler; rejected.

## 12. How it fits the family's rules

- **Owned state** (grout4rust): every proposal keeps state with its owner. Reactions hold no arm, views hold shared
  borrows only, and nothing proposes a shared `&mut`.
- **Injection through the single constructor** (grout4rust): a reaction is a plain struct with no arm and needs no fake,
  so the body builds it from data (O5).
- **Injection, all of it** (the family's coding rules): every dependency comes through the single constructor, so a
  coordinator holds as many arms as it has parts. Hence `arms` is reported and never refused.
- **One struct per file, the folder limits, the folder rule** (stern4rust, mudball4rust): a proposal names the files it
  creates and their folders, within stern4rust's limits and mudball4rust's rule (section 8).
- **Unused code** (deadwood4rust): a method nothing calls is neither an exposed step nor this tool's concern.
- **Public or private** (stern4rust): exposed steps are its cost; P2 and P6 lower them.
- **The order of the gates:** after shuck4rust, before mudball4rust. Its moves create files and structs that
  mudball4rust, dry4rust and crap4rust then measure.

## 13. Configuration, baseline, report

`octopus4rust.toml`, every key optional:

```toml
[refuse_at]
crossings = 6
knot = 8

[arms]
written = []            # traits taken as written whatever their receivers
read = []               # traits taken as read
composition_roots = []  # bodies exempt from crossings, besides those recognised

[placement]
max_files = 20          # files a proposal may leave in one folder
max_subfolders = 5      # subfolders a proposal may leave in one folder

[scope]
exclude = []
```

A threshold set to `false` is switched off: that figure refuses nothing. Any other value is a whole number from 1; an
unknown table or key is refused, and the tool exits 1 saying which. A trait named in both `written` and `read` is taken
as read. `[scope] exclude` leaves out every source file whose path from the workspace's root starts with one of its
entries, `"deployments/"` or `"crates/cli/src/generated.rs"`. Both files are read beside the manifest the run was given;
either may be absent, and every key takes its default.

`octopus4rust-baseline.json` holds each recorded body's path, name and figures, written by `--write-baseline`, which
records every body the thresholds would refuse with no baseline and exits 0:

```json
{
  "version": 1,
  "bodies": [{ "file": "crates/node/src/hub.rs", "name": "Hub", "crossings": 9, "knot": 14 }]
}
```

The report is text, or JSON with `--json`; both name every body refused, every figure risen and every proposal. The text
gives a body's refusals beneath its figures, `refused   crossings 7 reaches the threshold 6` or `refused   knot 12 rose
from the recorded 10`, and its last line counts the bodies refused; the JSON gives each body a `refused` list and the
report a `refused` count.

## 14. Architecture

The family's shape: a technology-free core and a shell.

- **`octopus4rust-core`** (library `octopus4rust`), `no_std`, no dependencies, `#![forbid(unsafe_code)]`: the model --
  bodies, arms, methods, paths, calls -- the figures, the verdict, the proposals and their after-figures, the what-if's
  edits, the baseline and its comparison. Plain data in, verdicts out.
- **`cargo-octopus4rust`** (library `octopus4rust_cli`), the shell: the command line, `check` and `what-if`; the members
  from `cargo metadata`; the syn reader; configuration (TOML), baseline (JSON); the ranking of the bodies judged, and the
  text and JSON reports drawn from it; its gates through serge4rust. The placement is the core's, reckoned from the paths
  of the source files read, which the reader hands over beside the bodies.
- **`validation/`** runs the built subcommand over `fixture/`, a workspace of its own with one case each: a clean body; a
  crossing path; a dispatch, which is a route; a record of arms; an aliased and a destructured record; a hand-off
  followed and one unresolved; a reader with interior mutability; a composition root; an exposed step; a body refused at
  exactly its threshold; a recorded figure risen.

## 15. Decisions

Settled by the owner on 2026-12-25, each as recommended.

| | decision | settled | rejected |
|---|---|---|---|
| O1 | what is an arm | fields typed by a trait and type parameters bounded by one, counted through records; a struct of the workspace with behaviour that holds arms counts as one arm and is judged as a body itself; plain data is state | also every struct with behaviour, arms or not |
| O2 | what is a crossing | a path writing two arms, each `match` arm and `if` branch a path of its own, so that a dispatch is a route | a method writing two arms: simpler, and it refuses the dispatcher of the shape it steers toward |
| O3 | written or read | from the receivers; interior mutability in a workspace implementation makes a trait written; a trait from outside the workspace is written | receivers only |
| O4 | what is refused | `crossings` and `knot`, defaults 6 and 8, each threshold the first value refused; `arms` and the other figures reported | `arms` refused too, at 10 |
| O5 | reactions | plain structs holding no arm, built by the body; were a reaction ever a trait, its methods take `&self` and it is only read, so it never crosses | reactions as injected traits throughout |
| O6 | composition roots | exempt from `crossings`, not from the knot | judged like any body |
| O7 | the baseline | a ratchet: a recorded figure may fall, never rise; re-recorded lower at the owner's word | thresholds only, no baseline: every octopus refused from the first run |
| O8 | exposed steps | reported, not refused | refused above a threshold |
| O9 | hand-offs | followed within the crate; an unresolved one counts as touching everything it is given -- written, unless lent by shared borrow -- and is named | never followed |
| O10 | the gate | in serge4rust, after shuck4rust and before mudball4rust; the commit message's scores stay grip and braintax | the knot added to the commit message's scores |
| O11 | the body's own calls | followed into the callee as a hand-off is, to the same depth, a callee of one path joined to the caller's and one of several branching it; the knot still summed over every method | own calls feeding `reach` alone, a crossing split across the body's own methods passing; the knot over entry methods alone |

O11 was settled on the same day, after slice 2's first run (section 11).

The details slices 1 to 5 settled as they were built were approved by the owner on the same day: each hand-off
recorded on the method that makes it, and the `wide hand-offs` figure P5 lowers (sections 5 and 6); a pair naming its
methods rather than their lines, and where a proposal's files go (section 8); every `what-if` edit naming its body, a
shared name written `Body@<file>`, `--move-method` without `--to`, and `what-if` never exiting 2 (section 9).

0.1.1, at the owner's word (2026-12-28): a body handing its record to a read-only view the reader could not follow was
credited with writing every arm of the record, and an arm lent through `as_ref` was taken as lent mutably, so collaborators
whose traits take `&self` alone were counted written. Both now read as the shared borrows they are (sections 4 and 5).
Neither change can raise a figure: each turns a write into a read, or leaves it.

## 16. How it is built

Slice by slice, each test first, under the family's gates from the first slice and under its own once it can judge;
[`PLAN.md`](PLAN.md) holds the slices and their tests. In outline:

0. The gates, the hooks, CI and the fixture's skeleton.
1. The core: the body model and the figures, over hand-built bodies.
2. The reader: `cargo metadata`, syn, a first `check` printing the figures as text and JSON; run read-only over the
   workspaces of section 11 to fix the defaults.
3. The verdict: thresholds, composition roots, baseline, configuration, exit codes.
4. The proposals, each with its after-figures and the files it would create.
5. `what-if`.
6. The gate in serge4rust, and each workspace adopting the tool with its baseline -- a release, at the owner's word.

## 17. Not in the first release

- Rewriting code: it proposes moves and scores them, and never edits.
- Macro expansion, and type parameters resolved to the types they are used with.
- Groups of arms found by more than connected components over the pairs above a weight; a community algorithm later,
  if P4 needs one.
- An enum of collaborators counted as its variants rather than as one arm.
- A loop read for more than one turn: its body is walked once, so a crossing that needs two turns -- a command written
  to one arm in one turn and to another in the next -- is seen only when both writes lie in the one turn read.
- The order of first writes on every path: the reaction offers and the reaction what-if read it on the widest paths
  kept, so an order seen only on a path dropped as lying within another is not seen.
