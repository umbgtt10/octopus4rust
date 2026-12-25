// Copyright 2026 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the MIT License
// SPDX-License-Identifier: MIT

use octopus4rust::edits::edit::Edit;
use octopus4rust::measures::arm_pair::ArmPair;
use octopus4rust::measures::body_figures::BodyFigures;
use octopus4rust::measures::body_measure::BodyMeasure;
use octopus4rust::model::access::Access;
use octopus4rust::model::arm::Arm;
use octopus4rust::model::arm_touch::ArmTouch;
use octopus4rust::model::body::Body;
use octopus4rust::model::method::Method;
use octopus4rust::model::method_path::MethodPath;
use octopus4rust::model::receiver::Receiver;
use octopus4rust::proposals::placed::Placed;
use octopus4rust::proposals::proposal::Proposal;
use octopus4rust::proposals::proposal_kind::ProposalKind;
use octopus4rust::verdict::figure::Figure;
use octopus4rust::verdict::refusal::Refusal;
use octopus4rust_cli::check::report::placed_proposal::PlacedProposal;
use octopus4rust_cli::check::report::ranked_body::RankedBody;
use octopus4rust_cli::check::report::text_report::TextReport;

fn ledger() -> Body {
    Body {
        name: String::from("Ledger"),
        file: String::from("one/src/lib.rs"),
        line: 4,
        arms: vec![
            Arm {
                name: String::from("store"),
                contract: String::from("Store"),
            },
            Arm {
                name: String::from("clock"),
                contract: String::from("Clock"),
            },
        ],
        methods: vec![Method {
            name: String::from("record"),
            line: 7,
            public: true,
            receiver: Receiver::Mutable,
            paths: vec![MethodPath {
                touches: vec![
                    ArmTouch {
                        arm: 0,
                        access: Access::Write,
                    },
                    ArmTouch {
                        arm: 1,
                        access: Access::Write,
                    },
                ],
            }],
            calls: Vec::new(),
            called_outside: true,
            helpers: Vec::new(),
            unresolved: vec![String::from("settle")],
        }],
        builder: false,
    }
}

fn ranked(body: &Body, root: bool, refusals: Vec<Refusal>) -> RankedBody<'_> {
    RankedBody {
        body,
        figures: BodyMeasure::new(body).figures(),
        root,
        unresolved: vec![String::from("settle")],
        refusals,
        pairs: Vec::new(),
        proposals: Vec::new(),
    }
}

fn reaction(files: &[&str]) -> PlacedProposal {
    PlacedProposal {
        proposal: Proposal {
            kind: ProposalKind::NameReaction,
            edits: vec![Edit::Reaction {
                from: String::from("store"),
                to: String::from("clock"),
            }],
            methods: vec![String::from("record")],
            design: true,
            after: vec![BodyFigures::default()],
            knot_after: 0,
        },
        placed: Placed {
            files: files.iter().map(|file| String::from(*file)).collect(),
            within: true,
        },
    }
}

#[test]
fn text_of_a_composition_root_says_so() {
    // Arrange
    let body = Body {
        builder: true,
        ..ledger()
    };

    // Act
    let text = TextReport::new(&[ranked(&body, true, Vec::new())]).text();

    // Assert
    assert!(text.starts_with("one/src/lib.rs:4  Ledger  composition root\n"));
}

#[test]
fn text_of_a_refused_body_names_each_refusal_and_counts_the_bodies_refused() {
    // Arrange
    let body = ledger();
    let refusals = vec![
        Refusal::Reached {
            figure: Figure::Crossings,
            value: 1,
            threshold: 1,
        },
        Refusal::Risen {
            figure: Figure::Knot,
            value: 1,
            recorded: 0,
        },
    ];

    // Act
    let text = TextReport::new(&[ranked(&body, false, refusals)]).text();

    // Assert
    assert_eq!(
        text,
        "one/src/lib.rs:4  Ledger\n\
         \x20 arms      2\n\
         \x20 crossings 1\n\
         \x20 knot      1\n\
         \x20 methods   1 (1 public, 0 exposed steps)   pairs 1   reach 2\n\
         \x20 joins 0   pass-throughs 0   routes 0   wide hand-offs 0\n\
         \x20 unresolved hand-offs  settle\n\
         \x20 refused   crossings 1 reaches the threshold 1\n\
         \x20 refused   knot 1 rose from the recorded 0\n\
         octopus4rust: 1 body read, knot 1, 1 refused\n"
    );
}

#[test]
fn text_of_a_refused_body_names_what_it_writes_together_and_its_proposals() {
    // Arrange
    let body = ledger();
    let refusals = vec![Refusal::Reached {
        figure: Figure::Crossings,
        value: 1,
        threshold: 1,
    }];
    let shown = RankedBody {
        pairs: vec![ArmPair {
            first: 0,
            second: 1,
            methods: vec![0],
        }],
        proposals: vec![reaction(&[
            "one/src/reactions/store_to_clock.rs",
            "one/src/facts_and_commands/store_fact.rs",
        ])],
        ..ranked(&body, false, refusals)
    };

    // Act
    let text = TextReport::new(&[shown]).text();

    // Assert
    assert_eq!(
        text,
        "one/src/lib.rs:4  Ledger\n\
         \x20 arms      2\n\
         \x20 crossings 1\n\
         \x20 knot      1\n\
         \x20 methods   1 (1 public, 0 exposed steps)   pairs 1   reach 2\n\
         \x20 joins 0   pass-throughs 0   routes 0   wide hand-offs 0\n\
         \x20 unresolved hand-offs  settle\n\
         \x20 refused   crossings 1 reaches the threshold 1\n\
         \x20 written together\n\
         \x20   store + clock   1 method: record\n\
         \x20 proposals, knot after\n\
         \x20   P3  reaction store -> clock, 1 method: record   knot 1 -> 0   design\n\
         \x20       files one/src/reactions/store_to_clock.rs, one/src/facts_and_commands/store_fact.rs\n\
         octopus4rust: 1 body read, knot 1, 1 refused\n"
    );
}

#[test]
fn text_of_a_refused_body_shows_five_pairs_and_proposals_and_counts_the_rest() {
    // Arrange
    let body = ledger();
    let refusals = vec![Refusal::Reached {
        figure: Figure::Crossings,
        value: 1,
        threshold: 1,
    }];
    let pair = ArmPair {
        first: 0,
        second: 1,
        methods: vec![0],
    };
    let shown = RankedBody {
        pairs: vec![pair; 7],
        proposals: vec![reaction(&[]); 6],
        ..ranked(&body, false, refusals)
    };

    // Act
    let text = TextReport::new(&[shown]).text();

    // Assert
    let counted: Vec<&str> = text.lines().filter(|line| line.contains("more")).collect();
    assert_eq!(
        (
            text.matches("store + clock").count(),
            text.matches("P3").count(),
            counted
        ),
        (
            5,
            5,
            vec![
                "    and 2 more pairs, in --json",
                "    and 1 more proposal, in --json"
            ]
        )
    );
}

#[test]
fn text_of_bodies_gives_each_body_s_figures_and_the_total_knot() {
    // Arrange
    let body = ledger();

    // Act
    let text = TextReport::new(&[ranked(&body, false, Vec::new())]).text();

    // Assert
    assert_eq!(
        text,
        "one/src/lib.rs:4  Ledger\n\
         \x20 arms      2\n\
         \x20 crossings 1\n\
         \x20 knot      1\n\
         \x20 methods   1 (1 public, 0 exposed steps)   pairs 1   reach 2\n\
         \x20 joins 0   pass-throughs 0   routes 0   wide hand-offs 0\n\
         \x20 unresolved hand-offs  settle\n\
         octopus4rust: 1 body read, knot 1\n"
    );
}

#[test]
fn text_of_no_body_says_none_was_read() {
    // Arrange & Act
    let text = TextReport::new(&[]).text();

    // Assert
    assert_eq!(text, "octopus4rust: 0 bodies read, knot 0\n");
}
