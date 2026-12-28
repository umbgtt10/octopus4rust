// Copyright 2026 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the MIT License
// SPDX-License-Identifier: MIT

use octopus4rust::model::access::Access;
use octopus4rust::model::arm_touch::ArmTouch;
use octopus4rust_cli::reading::walking::effects::ways::Ways;

fn touches(arms: &[usize]) -> Vec<ArmTouch> {
    arms.iter()
        .map(|arm| ArmTouch {
            arm: *arm,
            access: Access::Write,
        })
        .collect()
}

#[test]
fn ended_going_ways_take_the_rest_and_exited_ways_stay() {
    // Arrange
    let ways = Ways::new(vec![(touches(&[0]), false), (touches(&[3]), true)]);

    // Act
    let walks = ways.ended(&touches(&[1, 0]), false).walks();

    // Assert
    assert_eq!(
        walks,
        vec![(touches(&[0, 1, 0]), false), (touches(&[3]), true)]
    );
}

#[test]
fn finished_ways_within_a_wider_exited_way_are_dropped() {
    // Arrange
    let ways = Ways::new(vec![(touches(&[1]), false), (touches(&[1, 2]), true)]);

    // Act
    let finished = ways.finished();

    // Assert
    assert_eq!(finished, vec![touches(&[1, 2])]);
}

#[test]
fn pruned_going_way_within_an_exited_way_is_kept() {
    // Arrange
    let ways = Ways::new(vec![(touches(&[1]), false), (touches(&[1, 2]), true)]);

    // Act
    let walks = ways.pruned().walks();

    // Assert
    assert_eq!(
        walks,
        vec![(touches(&[1]), false), (touches(&[1, 2]), true)]
    );
}

#[test]
fn pruned_ways_alike_keep_the_first_and_drop_a_narrower_one() {
    // Arrange
    let ways = Ways::new(vec![
        (touches(&[2, 1]), false),
        (touches(&[1]), false),
        (touches(&[1, 2]), false),
    ]);

    // Act
    let walks = ways.pruned().walks();

    // Assert
    assert_eq!(walks, vec![(touches(&[2, 1]), false)]);
}

#[test]
fn through_exited_ways_take_nothing_more() {
    // Arrange
    let ways = Ways::new(vec![(touches(&[0]), true)]);
    let point = vec![Ways::new(vec![(touches(&[1]), false)])];

    // Act
    let walks = ways.through(&touches(&[2]), point).walks();

    // Assert
    assert_eq!(walks, vec![(touches(&[0]), true)]);
}

#[test]
fn through_going_ways_take_the_run_between_and_each_branch() {
    // Arrange
    let ways = Ways::new(vec![(touches(&[0]), false)]);
    let point = vec![
        Ways::new(vec![(touches(&[1]), false)]),
        Ways::new(vec![(touches(&[2]), true)]),
    ];

    // Act
    let walks = ways.through(&touches(&[3]), point).walks();

    // Assert
    assert_eq!(
        walks,
        vec![(touches(&[0, 3, 1]), false), (touches(&[0, 3, 2]), true)]
    );
}
