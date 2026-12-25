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
- **Receivers alone:** a door holding a `RefCell` behind `&self` would pass for a reader while changing state.
