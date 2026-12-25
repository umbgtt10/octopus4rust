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
use octopus4rust::proposals::placement::Placement;
use octopus4rust::proposals::placement_limits::PlacementLimits;
use octopus4rust::proposals::proposer::Proposer;
use octopus4rust::verdict::baseline::Baseline;
use octopus4rust::verdict::figure::Figure;
use octopus4rust::verdict::judge::Judge;
use octopus4rust::verdict::refusal::Refusal;
use octopus4rust::verdict::thresholds::Thresholds;
use octopus4rust_cli::check::report::body_ranking::BodyRanking;
use octopus4rust_cli::check::report::placed_proposal::PlacedProposal;

const LIMITS: PlacementLimits = PlacementLimits {
    files: 20,
    subfolders: 5,
};
const OFF: Thresholds = Thresholds {
    crossings: None,
    knot: None,
};
const ONE_CROSSING: Thresholds = Thresholds {
    crossings: Some(1),
    knot: None,
};

fn body(name: &str, file: &str, line: usize, methods: Vec<Method>) -> Body {
    Body {
        name: String::from(name),
        file: String::from(file),
        line,
        arms: (0..3)
            .map(|arm| Arm {
                name: format!("arm{arm}"),
                contract: String::from("Door"),
            })
            .collect(),
        methods,
        builder: false,
    }
}

fn method(name: &str, writes: &[usize], unresolved: &[&str], receiver: Receiver) -> Method {
    Method {
        name: String::from(name),
        line: 1,
        public: true,
        receiver,
        paths: vec![MethodPath {
            touches: writes
                .iter()
                .map(|arm| ArmTouch {
                    arm: *arm,
                    access: Access::Write,
                })
                .collect(),
        }],
        calls: Vec::new(),
        called_outside: true,
        helpers: Vec::new(),
        unresolved: unresolved.iter().map(|name| String::from(*name)).collect(),
    }
}

#[test]
fn ranked_bodies_carry_the_refusals_the_judge_gives() {
    // Arrange
    let bodies = vec![body(
        "Hub",
        "a.rs",
        1,
        vec![method("step", &[0, 1], &[], Receiver::Mutable)],
    )];
    let baseline = Baseline::default();

    // Act
    let ranked = BodyRanking::new(
        &bodies,
        &Judge::new(ONE_CROSSING, &baseline),
        &[],
        &Placement::new(&[], LIMITS),
    )
    .ranked()
    .remove(0);

    // Assert
    assert_eq!(
        ranked.refusals,
        vec![Refusal::Reached {
            figure: Figure::Crossings,
            value: 1,
            threshold: 1
        }]
    );
}

#[test]
fn ranked_bodies_carry_their_figures_whether_they_are_roots_and_their_unresolved_hand_offs() {
    // Arrange
    let bodies = vec![body(
        "Builder",
        "a.rs",
        1,
        vec![
            method("new", &[0, 1], &["settle", "apply"], Receiver::Absent),
            method("build", &[], &["settle"], Receiver::Owned),
        ],
    )];

    // Act
    let baseline = Baseline::default();
    let ranked = BodyRanking::new(
        &bodies,
        &Judge::new(OFF, &baseline),
        &[],
        &Placement::new(&[], LIMITS),
    )
    .ranked()
    .remove(0);

    // Assert
    assert_eq!((ranked.figures.knot, ranked.figures.crossings), (1, 1));
    assert!(ranked.root);
    assert_eq!(
        ranked.unresolved,
        vec![String::from("apply"), String::from("settle")]
    );
}

#[test]
fn ranked_bodies_come_by_knot_then_crossings_then_place() {
    // Arrange
    let bodies = vec![
        body(
            "Low",
            "a.rs",
            1,
            vec![method("m", &[0], &[], Receiver::Mutable)],
        ),
        body(
            "Second",
            "b.rs",
            9,
            vec![method("m", &[0, 1], &[], Receiver::Mutable)],
        ),
        body(
            "First",
            "b.rs",
            2,
            vec![method("m", &[0, 1], &[], Receiver::Mutable)],
        ),
        body(
            "Top",
            "c.rs",
            1,
            vec![method("m", &[0, 1, 2], &[], Receiver::Mutable)],
        ),
    ];

    // Act
    let baseline = Baseline::default();
    let names: Vec<String> = BodyRanking::new(
        &bodies,
        &Judge::new(OFF, &baseline),
        &[],
        &Placement::new(&[], LIMITS),
    )
    .ranked()
    .iter()
    .map(|ranked| ranked.body.name.clone())
    .collect();

    // Assert
    assert_eq!(names, vec!["Top", "First", "Second", "Low"]);
}

#[test]
fn ranked_bodies_named_as_composition_roots_are_roots_spared_their_crossings() {
    // Arrange
    let bodies = vec![body(
        "Hub",
        "a.rs",
        1,
        vec![method("step", &[0, 1], &[], Receiver::Mutable)],
    )];
    let baseline = Baseline::default();
    let roots = [String::from("Hub")];

    // Act
    let ranked = BodyRanking::new(
        &bodies,
        &Judge::new(ONE_CROSSING, &baseline),
        &roots,
        &Placement::new(&[], LIMITS),
    )
    .ranked()
    .remove(0);

    // Assert
    assert_eq!((ranked.root, ranked.refusals), (true, Vec::new()));
}

#[test]
fn ranked_bodies_not_refused_carry_no_pair_and_no_proposal() {
    // Arrange
    let bodies = vec![body(
        "Hub",
        "src/hub.rs",
        1,
        vec![method("record", &[0, 1], &[], Receiver::Mutable)],
    )];
    let baseline = Baseline::default();

    // Act
    let ranked = BodyRanking::new(
        &bodies,
        &Judge::new(OFF, &baseline),
        &[],
        &Placement::new(&[], LIMITS),
    )
    .ranked();

    // Assert
    assert_eq!((ranked[0].pairs.len(), ranked[0].proposals.len()), (0, 0));
}

#[test]
fn ranked_refused_bodies_carry_their_pairs_and_their_proposals_placed() {
    // Arrange
    let bodies = vec![body(
        "Hub",
        "src/hub.rs",
        1,
        vec![
            method("record", &[0, 1], &[], Receiver::Mutable),
            method("replay", &[1, 0], &[], Receiver::Mutable),
        ],
    )];
    let baseline = Baseline::default();
    let paths = vec![String::from("src/hub.rs")];
    let placement = Placement::new(&paths, LIMITS);

    // Act
    let ranked = BodyRanking::new(
        &bodies,
        &Judge::new(ONE_CROSSING, &baseline),
        &[],
        &placement,
    )
    .ranked();

    // Assert
    let proposals: Vec<PlacedProposal> = Proposer::new(&bodies[0])
        .propose()
        .into_iter()
        .map(|proposal| PlacedProposal {
            placed: placement.placed("src/hub.rs", &proposal),
            proposal,
        })
        .collect();
    assert_eq!(
        (&ranked[0].pairs, &ranked[0].proposals),
        (&BodyMeasure::new(&bodies[0]).pairs(), &proposals)
    );
}
