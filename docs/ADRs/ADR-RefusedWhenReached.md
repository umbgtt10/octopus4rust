# ADR-RefusedWhenReached

## Status

- **Status:** Accepted (the owner, 2026-12-25)
- **Date:** 2026-12-25

## Context

The owner asked for the build broken "as soon as a specific, configurable threshold is reached or crossed". A workspace
adopting the tool already holds octopuses, which a change of design will take days to unwind, and its build must stay
green meanwhile without letting them grow.

## Decision

- Each refused figure -- `crossings` and `knot` -- has a threshold in `octopus4rust.toml`, the first value refused.
  Defaults 6 and 8; each can be changed or switched off. `arms` is reported, never refused.
- The bodies refused on adoption are recorded in `octopus4rust-baseline.json`, figure by figure. A recorded body is
  refused when any figure rises; any other body at the thresholds. A figure is re-recorded only lower, at the owner's
  word.
- Composition roots -- builders, as grout4rust recognises them, and bodies whose every method is a constructor or
  consumes `self` -- are exempt from `crossings`. Their knot counts.
- Exit 0 when no body is refused, 2 when one is, 1 when the tool cannot run.

## Forcing constraints / Evidence

- **"Reached or crossed"** is the owner's wording: the threshold is refused, not allowed.
- **The defaults separate cleanly** (the design's section 11): over 455 structs holding arms, 6 reach `knot = 8`, five
  of them bodies that coordinate other parts and one a composition root; 388 have a knot of 0 and 50 a knot of 1 or 2.
- **A ratchet is how the family adopts a gate**: mudball4rust's figures and dry4rust's groups were recorded on arrival
  and may only fall.
- **Assembling arms is a composition root's job**, and a builder holds every arm of what it builds.
- **A coordinator of ten parts holds ten arms.** The family injects every dependency through the single constructor, and
  the shape the design steers toward lets a body hold any number; a threshold on arms would refuse that shape. Over the
  probe, ten arms or more caught no body the knot did not.

## Rejected alternatives

- **Thresholds without a baseline:** every existing octopus red from the first run, the gate unusable until each is
  unwound.
- **The knot alone:** `crossings` names the methods to move, which the knot sums away.
- **`arms` refused at 10,** as first proposed: it contradicts the shape the design steers toward and the family's rule of
  injecting every dependency, and refuses nothing the knot misses.
