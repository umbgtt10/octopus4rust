# ADR-ArmsCountThroughRecords

## Status

- **Status:** Accepted (the owner, 2026-12-25)
- **Date:** 2026-12-25

## Context

A body holds collaborators. The family injects them through a single constructor, as traits where a test needs a fake,
so a collaborator is almost always a field typed by a trait. A body holding many is often given one field instead: a
record bundling them all, which reads as one field and hides none of the coupling.

## Decision

An **arm** is a field typed by a trait -- `Box<dyn T>`, `Rc<dyn T>`, `Arc<dyn T>`, `&dyn T` -- or by a type parameter
bounded by a trait, or a struct of the workspace that has behaviour and itself holds arms, which counts as one arm and
is judged as a body of its own. A record -- public fields and derives, no behaviour -- is looked through: each arm in it
is an arm of its holder, and the record is never judged itself. Every other field is state.

## Forcing constraints / Evidence

- **Bundling is how octopuses hide.** Protocol A's hub has one field, a record of eight arms; protocol B's hub has two,
  bundling ten. Counted by fields they hold one and two collaborators.
- **A struct with behaviour encapsulates.** Calls into it pass through its own methods, which decide what each touches;
  its arms are its own concern, measured when it is judged.
- **Data couples nothing.** A limit, a configuration or a counter is read where it is needed; it carries no rule of its
  own that a crossing could tangle.

## Rejected alternatives

- **Counting fields:** a record would make any octopus look small.
- **Every struct with behaviour an arm, whatever it holds:** a body using a parser or a buffer would grow arms for
  helpers that hold no collaborator, and refuse code that composes nothing.
