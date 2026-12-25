// Copyright 2026 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the MIT License
// SPDX-License-Identifier: MIT

use octopus4rust::measures::body_measure::BodyMeasure;
use octopus4rust::model::access::Access;
use octopus4rust::model::arm::Arm;
use octopus4rust::model::arm_touch::ArmTouch;
use octopus4rust::model::body::Body;
use octopus4rust::model::method::Method;
use octopus4rust::model::method_path::MethodPath;
use octopus4rust::model::receiver::Receiver;
use octopus4rust::verdict::figure::Figure;
use octopus4rust::verdict::refusal::Refusal;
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
         \x20 joins 0   pass-throughs 0   routes 0\n\
         \x20 unresolved hand-offs  settle\n\
         \x20 refused   crossings 1 reaches the threshold 1\n\
         \x20 refused   knot 1 rose from the recorded 0\n\
         octopus4rust: 1 body read, knot 1, 1 refused\n"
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
         \x20 joins 0   pass-throughs 0   routes 0\n\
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
