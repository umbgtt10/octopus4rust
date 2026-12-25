# ADR-EveryRefusalProposesAMove

## Status

- **Status:** Accepted (the owner, 2026-12-25)
- **Date:** 2026-12-25

## Context

The owner asked that a refusal come with "inputs, suggestions, figures and proposals to unwind the knot". A figure alone
says that a body is tangled, not where: the literature's metrics flag a class and leave the concepts to be found by hand
(Fokaefs et al., 2012), and an octopus has no disjoint group for a clustering to offer.

## Decision

Every refused body is reported with its figures, its methods by kind with the arms each writes and reads, and its pairs
with the methods writing both. Then proposals, ranked by how far each lowers the knot: hand an only-read arm to the arms
that need it; move the pass-throughs onto their arms or into a read-only view; name a reaction for each frequent pair,
in the direction the calls are made; split the body where its arms fall into groups, or say that they do not; narrow a
hand-off to the arms it uses; test exposed steps through their arms. Each proposal carries the figures it would leave,
computed by applying it to the body's model, the methods it moves and their `file:line`, the files it creates and their
folders -- within stern4rust's folder limits and mudball4rust's folder rule -- and whether it is mechanical or a decision
of design. `what-if` applies any of them, or a combination, and prints the figures before and after. The text
report and the JSON say the same.

## Forcing constraints / Evidence

- **A coding agent can act on a scored move**, not on a figure; mudball4rust's breakdown and its `what-if` were built
  for the same reason (its ADR-TheScoreExplainsItself).
- **An octopus is unwound by a handful of known moves:** Fowler's Move Method for the pass-throughs, the process
  manager (Hohpe and Woolf, 2003) for the crossings, injection for the cross-cutting readers. What varies is where, and
  that is what the body's model knows.
- **Scoring before moving** is how Extract Class tools rank their candidates: JDeodorant measures each before proposing
  it.

## Rejected alternatives

- **Figures only:** the owner's request is the proposals.
- **Rewriting the code:** a move of design needs a decision the tool cannot make -- the order of a reaction's effects,
  the name of a fact. It proposes and scores; it never edits.
