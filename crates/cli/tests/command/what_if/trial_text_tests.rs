// Copyright 2026 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the MIT License
// SPDX-License-Identifier: MIT

use octopus4rust::edits::edit::Edit;
use octopus4rust::edits::edited_body::EditedBody;
use octopus4rust::edits::part_figures::PartFigures;
use octopus4rust::measures::body_figures::BodyFigures;
use octopus4rust::model::body::Body;
use octopus4rust_cli::command::what_if::trial_text::TrialText;

fn body(name: &str, file: &str, line: usize) -> Body {
    Body {
        name: String::from(name),
        file: String::from(file),
        line,
        arms: Vec::new(),
        methods: Vec::new(),
        builder: false,
    }
}

fn figures(arms: usize, crossings: usize, knot: usize, methods: usize) -> BodyFigures {
    BodyFigures {
        arms,
        crossings,
        knot,
        pairs: crossings,
        methods,
        reach: arms,
        ..BodyFigures::default()
    }
}

fn part(name: &str, figures: BodyFigures) -> PartFigures {
    PartFigures {
        name: String::from(name),
        figures,
    }
}

#[test]
fn text_of_a_split_shows_the_figures_before_and_each_part_after() {
    // Arrange
    let hub = body("Hub", "src/hub.rs", 3);
    let edited = [EditedBody {
        body: &hub,
        edits: vec![
            Edit::Split {
                groups: vec![
                    vec![String::from("store")],
                    vec![String::from("log"), String::from("queue")],
                ],
            },
            Edit::HandOut {
                arm: String::from("queue"),
            },
        ],
        before: figures(3, 1, 1, 3),
        after: vec![
            part("Hub[store]", figures(1, 0, 0, 2)),
            part("Hub[log, queue]", figures(1, 0, 0, 2)),
        ],
    }];

    // Act
    let text = TrialText::new(&edited).text();

    // Assert
    assert_eq!(
        text,
        "src/hub.rs:3  Hub\n  edit      split store | log, queue\n  edit      hand-out queue\n  before    arms 3   crossings 1   knot 1   pairs 1   methods 3   reach 3\n  after     Hub[store]        arms 1   crossings 0   knot 0   pairs 0   methods 2   reach 1\n            Hub[log, queue]   arms 1   crossings 0   knot 0   pairs 0   methods 2   reach 1\noctopus4rust: what-if over 1 body, knot 1 -> 0, nothing written\n"
    );
}

#[test]
fn text_of_two_bodies_sums_their_knots_before_and_after() {
    // Arrange
    let hub = body("Hub", "src/hub.rs", 3);
    let ledger = body("Ledger", "src/ledger.rs", 9);
    let moved = Edit::MoveMethod {
        method: String::from("record"),
    };
    let edited = [
        EditedBody {
            body: &hub,
            edits: vec![moved.clone()],
            before: figures(2, 1, 1, 3),
            after: vec![part("Hub", figures(2, 0, 0, 2))],
        },
        EditedBody {
            body: &ledger,
            edits: vec![moved],
            before: figures(2, 6, 6, 7),
            after: vec![part("Ledger", figures(2, 2, 2, 6))],
        },
    ];

    // Act
    let text = TrialText::new(&edited).text();

    // Assert
    assert!(
        text.ends_with(
            "  after     Ledger   arms 2   crossings 2   knot 2   pairs 2   methods 6   reach 2\noctopus4rust: what-if over 2 bodies, knot 7 -> 2, nothing written\n"
        ),
        "{text}"
    );
}
