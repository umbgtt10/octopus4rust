# ADR-ACrossingIsAPathWritingTwoArms

## Status

- **Status:** Accepted (the owner, 2026-12-25)
- **Date:** 2026-12-25

## Context

An octopus is made of methods that change two parts at once: the rule joining them lives in the body. What should be
refused is that, not a body's size: a coordinator that hands each input to one part, and each command to one part, holds
many arms and tangles none of them.

## Decision

A **crossing** is a path through a method's body that **writes** two arms or more. Each arm of a `match` and each
branch of an `if` begins a path of its own, so a dispatch -- each case handed to one arm -- is a route. An arm is
written by a call taking `&mut self` or `self` and read by one taking `&self`; a trait whose implementations in the
workspace hold a `Cell`, a `RefCell`, a lock or an atomic is written whatever its receivers say, and a trait from outside
the workspace is taken as written. A path touching several arms and writing at most one is a **join**, counted and not
refused. The **knot** adds up, over every method, the arms its most-writing path writes beyond the first.

A call to the body's own method is followed into it, as a hand-off is, to the same depth: a callee of one path joins
the caller's path, and one of several branches it, a branch for each of its paths. A crossing split across the body's
own methods is still a crossing, counted in each method that carries it (O11, the owner, 2026-12-25, after slice 2's
first run).

## Forcing constraints / Evidence

- **The target shape must score zero** (the design's section 10): the body steps one arm, hands its facts to reactions
  that hold no arm, and dispatches each command to its arm. Counted by method, its dispatcher writes every arm; counted
  by path, each case writes one.
- **A read does not tangle state.** Notifying an observer or consulting a clock beside a write adds no rule between two
  parts' states. Interior mutability is the exception the receivers cannot show, hence the rule for it.
- **Reactions stay outside the count** as plain structs holding no arm (O5). Were one ever a trait, its methods take
  `&self` and return commands: it is read, and never crosses.

## Rejected alternatives

- **By method:** simpler to read, and it refuses the dispatcher of the very shape it asks for.
- **Any two arms touched, read or written:** every write beside a notification would count, and the observer, met
  everywhere, would dominate every body's figure.
- **Own calls feeding `reach` alone:** a method calling only the body's own methods is a route whatever they write,
  so any crossing passes once each of its writes moves into a method of its own. Measured, protocol A's hub fell from
  the probe's knot of 36 to 7 that way; followed, its knot is 112.
- **The knot over entry methods alone**, those no other method of the body calls: each crossing counted once, but a
  hub funnelling everything through one handler scores the handler alone -- 3 for protocol A's hub.
- **Receivers alone:** a door holding a `RefCell` behind `&self` would pass for a reader while changing state.

## Amendment (0.1.1, 2026-12-28)

A shared borrow is a read. An arm lent as `&x`, `x.as_ref()` or `x.as_deref()` can be called only through `&self`, so
lending it so reads it -- unless its trait is written whatever its receivers (interior mutability in a workspace
implementation, a supertrait from outside the workspace) or is itself from outside the workspace. Until 0.1.1 the
`as_ref` and `as_deref` forms were taken as lending mutably, which counted collaborators whose traits take `&self` alone
as written and made crossings of paths that write one arm.

## Amendment (0.1.2, 2026-12-29)

A path goes on through every branch point after the one that opened it, taking a branch of each, so two steps in
sequence meet on it. Until 0.1.2 a path took one branch of one branch point, with every straight touch first: a method
stepping one arm and handing the commands to another in the same call read as a join, where the design's section 10
counts it a crossing, a knot of one for that method. Only the widest paths are kept -- a path whose touches all lie in
another adds nothing to any figure -- so the reading stays polynomial.
