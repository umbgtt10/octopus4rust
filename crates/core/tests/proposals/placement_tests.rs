// Copyright 2026 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the MIT License
// SPDX-License-Identifier: MIT

use octopus4rust::edits::edit::Edit;
use octopus4rust::proposals::placed::Placed;
use octopus4rust::proposals::placement::Placement;
use octopus4rust::proposals::placement_limits::PlacementLimits;
use octopus4rust::proposals::proposal::Proposal;
use octopus4rust::proposals::proposal_kind::ProposalKind;

const HUB: &str = "node/src/hub.rs";
const LIMITS: PlacementLimits = PlacementLimits {
    files: 20,
    subfolders: 5,
};

fn files(files: &[&str]) -> Vec<String> {
    files.iter().map(|file| String::from(*file)).collect()
}

fn proposal(kind: ProposalKind, edits: Vec<Edit>) -> Proposal {
    Proposal {
        kind,
        edits,
        methods: Vec::new(),
        design: false,
        after: Vec::new(),
        knot_after: 0,
    }
}

fn reaction() -> Proposal {
    proposal(
        ProposalKind::NameReaction,
        vec![Edit::Reaction {
            from: String::from("parts.consensus"),
            to: String::from("discovery"),
        }],
    )
}

fn workspace(more: &[String]) -> Vec<String> {
    files(&[HUB, "node/src/lib.rs"])
        .into_iter()
        .chain(more.iter().cloned())
        .collect()
}

#[test]
fn placed_of_a_fact_or_command_already_there_reuses_it() {
    // Arrange
    let paths = workspace(&files(&["node/src/facts_and_commands/consensus_fact.rs"]));

    // Act
    let placed = Placement::new(&paths, LIMITS).placed(HUB, &reaction());

    // Assert
    assert_eq!(
        placed.files,
        files(&[
            "node/src/reactions/consensus_to_discovery.rs",
            "node/src/facts_and_commands/discovery_command.rs",
        ])
    );
}

#[test]
fn placed_of_a_move_a_hand_out_a_narrowing_or_a_test_creates_no_file() {
    // Arrange
    let paths = workspace(&[]);
    let placement = Placement::new(&paths, LIMITS);
    let moved = || Edit::MoveMethod {
        method: String::from("put"),
    };
    let proposals = [
        proposal(
            ProposalKind::HandOutReader,
            vec![Edit::HandOut {
                arm: String::from("clock"),
            }],
        ),
        proposal(ProposalKind::MoveOntoArm, vec![moved()]),
        proposal(ProposalKind::OneGroup, Vec::new()),
        proposal(
            ProposalKind::NarrowHandOff,
            vec![Edit::Narrow {
                method: String::from("settle"),
            }],
        ),
        proposal(ProposalKind::TestThroughArm, vec![moved()]),
    ];

    // Act
    let placed = proposals.map(|proposal| placement.placed(HUB, &proposal));

    // Assert
    assert_eq!(
        placed,
        [(); 5].map(|_| Placed {
            files: Vec::new(),
            within: true,
        })
    );
}

#[test]
fn placed_of_a_reaction_puts_it_in_reactions_and_its_fact_and_command_in_a_folder_of_their_own() {
    // Arrange
    let paths = workspace(&[]);

    // Act
    let placed = Placement::new(&paths, LIMITS).placed(HUB, &reaction());

    // Assert
    assert_eq!(
        placed,
        Placed {
            files: files(&[
                "node/src/reactions/consensus_to_discovery.rs",
                "node/src/facts_and_commands/consensus_fact.rs",
                "node/src/facts_and_commands/discovery_command.rs",
            ]),
            within: true,
        }
    );
}

#[test]
fn placed_of_a_split_puts_each_part_beside_the_body() {
    // Arrange
    let paths = workspace(&[]);
    let split = proposal(
        ProposalKind::SplitBody,
        vec![Edit::Split {
            groups: vec![
                files(&["parts.consensus", "security"]),
                files(&["discovery"]),
            ],
        }],
    );

    // Act
    let placed = Placement::new(&paths, LIMITS).placed(HUB, &split);

    // Assert
    assert_eq!(
        placed.files,
        files(&["node/src/hub_consensus.rs", "node/src/hub_discovery.rs"])
    );
}

#[test]
fn placed_of_a_view_puts_it_beside_the_body() {
    // Arrange
    let paths = workspace(&[]);

    // Act
    let placed = Placement::new(&paths, LIMITS)
        .placed(HUB, &proposal(ProposalKind::MoveIntoView, Vec::new()));

    // Assert
    assert_eq!(placed.files, files(&["node/src/hub_view.rs"]));
}

#[test]
fn placed_of_more_reactions_than_a_folder_holds_groups_them_by_arm() {
    // Arrange
    let held: Vec<String> = (0..20)
        .map(|at| format!("node/src/reactions/held_{at}.rs"))
        .collect();
    let paths = workspace(&held);

    // Act
    let placed = Placement::new(&paths, LIMITS).placed(HUB, &reaction());

    // Assert
    assert_eq!(
        placed,
        Placed {
            files: files(&[
                "node/src/reactions/consensus/consensus_to_discovery.rs",
                "node/src/facts_and_commands/consensus_fact.rs",
                "node/src/facts_and_commands/discovery_command.rs",
            ]),
            within: true,
        }
    );
}

#[test]
fn placed_past_the_files_a_folder_holds_is_not_within_the_limits() {
    // Arrange
    let held: Vec<String> = (0..18).map(|at| format!("node/src/held_{at}.rs")).collect();
    let paths = workspace(&held);

    // Act
    let placed = Placement::new(&paths, LIMITS)
        .placed(HUB, &proposal(ProposalKind::MoveIntoView, Vec::new()));

    // Assert
    assert_eq!(
        placed,
        Placed {
            files: files(&["node/src/hub_view.rs"]),
            within: false,
        }
    );
}

#[test]
fn placed_past_the_subfolders_a_folder_holds_is_not_within_the_limits() {
    // Arrange
    let held: Vec<String> = ["a", "b", "c", "d"]
        .iter()
        .map(|folder| format!("node/src/{folder}/held.rs"))
        .collect();
    let paths = workspace(&held);

    // Act
    let placed = Placement::new(&paths, LIMITS).placed(HUB, &reaction());

    // Assert
    assert!(!placed.within);
}
