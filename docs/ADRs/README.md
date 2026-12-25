# Architecture decision records

Each decision, what forced it, and what it costs. The design ([`../DESIGN.md`](../DESIGN.md)) says how the pieces fit;
these say why each is the way it is. All are proposed, for the owner to settle with the design's decisions O1 to O10.

| ADR | status | decides |
|---|---|---|
| [ADR-ArmsCountThroughRecords](ADR-ArmsCountThroughRecords.md) | Proposed | an arm is a collaborator typed by a trait; a record's arms count for its holder, so bundling them hides nothing (O1) |
| [ADR-ACrossingIsAPathWritingTwoArms](ADR-ACrossingIsAPathWritingTwoArms.md) | Proposed | a crossing is a path writing two arms, read from the receivers, so a dispatch is a route and a read never crosses (O2, O3, O5) |
| [ADR-RefusedWhenReached](ADR-RefusedWhenReached.md) | Proposed | crossings and the knot refused at thresholds whose value is the first refused, arms reported, a baseline that only falls, composition roots exempt from crossings (O4, O6, O7) |
| [ADR-EveryRefusalProposesAMove](ADR-EveryRefusalProposesAMove.md) | Proposed | every refused body comes with its pairs and the moves that would unwind it, each scored before it is made |
| [ADR-ReadWithSyn](ADR-ReadWithSyn.md) | Proposed | the bodies read with syn, hand-offs followed within the crate, no semantic index (O9) |
