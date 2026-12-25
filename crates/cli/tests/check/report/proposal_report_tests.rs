// Copyright 2026 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the MIT License
// SPDX-License-Identifier: MIT

use octopus4rust::edits::edit::Edit;
use octopus4rust::measures::body_figures::BodyFigures;
use octopus4rust::proposals::placed::Placed;
use octopus4rust::proposals::proposal::Proposal;
use octopus4rust::proposals::proposal_kind::ProposalKind;
use octopus4rust_cli::check::report::placed_proposal::PlacedProposal;
use octopus4rust_cli::check::report::proposal_report::ProposalReport;
use serde_json::json;

fn names(names: &[&str]) -> Vec<String> {
    names.iter().map(|name| String::from(*name)).collect()
}

fn placed(
    kind: ProposalKind,
    edits: Vec<Edit>,
    methods: &[&str],
    files: &[&str],
    within: bool,
) -> PlacedProposal {
    PlacedProposal {
        proposal: Proposal {
            kind,
            edits,
            methods: names(methods),
            design: kind == ProposalKind::NameReaction,
            after: vec![BodyFigures::default()],
            knot_after: 2,
        },
        placed: Placed {
            files: names(files),
            within,
        },
    }
}

#[test]
fn lines_of_a_proposal_creating_files_name_them_and_say_when_they_pass_the_limits() {
    // Arrange
    let within = placed(
        ProposalKind::MoveIntoView,
        Vec::new(),
        &["peek"],
        &["src/hub_view.rs"],
        true,
    );
    let past = placed(
        ProposalKind::MoveIntoView,
        Vec::new(),
        &["peek"],
        &["src/hub_view.rs"],
        false,
    );

    // Act
    let lines = [&within, &past].map(|proposal| ProposalReport::new(proposal, 3).lines().remove(1));

    // Assert
    assert_eq!(
        lines,
        [
            String::from("files src/hub_view.rs"),
            String::from("files src/hub_view.rs, past the placement limits"),
        ]
    );
}

#[test]
fn lines_of_each_kind_say_what_it_moves_the_knot_it_leaves_and_whether_it_needs_design() {
    // Arrange
    let proposals = [
        placed(
            ProposalKind::HandOutReader,
            vec![Edit::HandOut {
                arm: String::from("clock"),
            }],
            &["record", "replay"],
            &[],
            true,
        ),
        placed(ProposalKind::MoveOntoArm, Vec::new(), &["put"], &[], true),
        placed(
            ProposalKind::MoveIntoView,
            Vec::new(),
            &["peek", "total"],
            &[],
            true,
        ),
        placed(
            ProposalKind::NameReaction,
            vec![Edit::Reaction {
                from: String::from("store"),
                to: String::from("clock"),
            }],
            &["record"],
            &[],
            true,
        ),
        placed(
            ProposalKind::SplitBody,
            vec![Edit::Split {
                groups: vec![names(&["store", "log"]), names(&["clock"])],
            }],
            &[],
            &[],
            true,
        ),
        placed(ProposalKind::OneGroup, Vec::new(), &[], &[], true),
        placed(
            ProposalKind::NarrowHandOff,
            Vec::new(),
            &["settle"],
            &[],
            true,
        ),
        placed(
            ProposalKind::TestThroughArm,
            Vec::new(),
            &["tick"],
            &[],
            true,
        ),
    ];

    // Act
    let lines: Vec<Vec<String>> = proposals
        .iter()
        .map(|proposal| ProposalReport::new(proposal, 3).lines())
        .collect();

    // Assert
    assert_eq!(
        lines,
        vec![
            names(&["P1  hand out clock, 2 methods: record, replay   knot 3 -> 2   mechanical"]),
            names(&["P2  pass-throughs onto their arms, 1 method: put   knot 3 -> 2   mechanical"]),
            names(&["P2  queries into a view, 2 methods: peek, total   knot 3 -> 2   mechanical"]),
            names(&["P3  reaction store -> clock, 1 method: record   knot 3 -> 2   design"]),
            names(&["P4  split into 2 bodies: store, log | clock   knot 3 -> 2   mechanical"]),
            names(&["P4  one group: no split would help   knot 3 -> 2   mechanical"]),
            names(&["P5  narrow the hand-offs, 1 method: settle   knot 3 -> 2   mechanical"]),
            names(&[
                "P6  exposed steps through their arms, 1 method: tick   knot 3 -> 2   mechanical"
            ]),
        ]
    );
}

#[test]
fn value_of_a_proposal_gives_its_code_kind_edits_methods_figures_and_files() {
    // Arrange
    let proposal = placed(
        ProposalKind::NameReaction,
        vec![Edit::Reaction {
            from: String::from("store"),
            to: String::from("clock"),
        }],
        &["record"],
        &["src/reactions/store_to_clock.rs"],
        true,
    );

    // Act
    let value = ProposalReport::new(&proposal, 3).value();

    // Assert
    assert_eq!(
        value,
        json!({
            "code": "P3",
            "kind": "name_reaction",
            "edits": [{ "reaction": { "from": "store", "to": "clock" } }],
            "methods": ["record"],
            "design": true,
            "knot_before": 3,
            "knot_after": 2,
            "after": [{
                "arms": 0, "crossings": 0, "knot": 0, "pairs": 0, "methods": 0, "public": 0,
                "joins": 0, "pass_throughs": 0, "routes": 0, "exposed_steps": 0,
                "wide_hand_offs": 0, "reach": 0
            }],
            "files": ["src/reactions/store_to_clock.rs"],
            "within": true
        })
    );
}
