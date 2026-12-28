// Copyright 2026 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the MIT License
// SPDX-License-Identifier: MIT

use octopus4rust::model::access::Access;
use octopus4rust::model::arm_touch::ArmTouch;
use octopus4rust::model::method_path::MethodPath;
use octopus4rust_cli::reading::walking::effects::path_run::PathRun;
use octopus4rust_cli::reading::walking::effects::run_paths::RunPaths;

fn exiting(arms: &[usize], branches: Vec<Vec<PathRun>>) -> PathRun {
    PathRun {
        exited: true,
        ..run(arms, branches)
    }
}

fn path(arms: &[usize]) -> MethodPath {
    MethodPath {
        touches: touches(arms),
    }
}

fn point(from: usize, runs: Vec<PathRun>) -> Vec<PathRun> {
    runs.into_iter()
        .map(|run| PathRun { from, ..run })
        .collect()
}

fn run(arms: &[usize], branches: Vec<Vec<PathRun>>) -> PathRun {
    PathRun {
        touches: touches(arms),
        branches,
        from: 0,
        exited: false,
    }
}

fn touches(arms: &[usize]) -> Vec<ArmTouch> {
    arms.iter()
        .map(|arm| ArmTouch {
            arm: *arm,
            access: Access::Write,
        })
        .collect()
}

#[test]
fn paths_alike_through_two_branch_points_are_counted_once() {
    // Arrange
    let run = run(
        &[],
        vec![
            point(0, vec![run(&[1], Vec::new()), run(&[1], Vec::new())]),
            point(0, vec![run(&[2], Vec::new())]),
        ],
    );

    // Act
    let paths = RunPaths::new(&run).paths();

    // Assert
    assert_eq!(paths, vec![path(&[1, 2])]);
}

#[test]
fn paths_of_a_branch_exiting_after_its_own_branch_stop_at_the_outer_branch() {
    // Arrange
    let inner = exiting(&[1], vec![point(1, vec![run(&[2], Vec::new())])]);
    let run = run(&[0, 3], vec![point(1, vec![inner])]);

    // Act
    let paths = RunPaths::new(&run).paths();

    // Assert
    assert_eq!(paths, vec![path(&[0, 1, 2])]);
}

#[test]
fn paths_of_a_branch_exiting_at_the_first_point_take_nothing_after_it() {
    // Arrange
    let run = run(
        &[0, 1],
        vec![
            point(1, vec![exiting(&[2], Vec::new()), run(&[], Vec::new())]),
            point(1, vec![run(&[3], Vec::new())]),
        ],
    );

    // Act
    let paths = RunPaths::new(&run).paths();

    // Assert
    assert_eq!(paths, vec![path(&[0, 2]), path(&[0, 3, 1])]);
}

#[test]
fn paths_of_a_branch_that_exits_carry_only_the_run_before_it() {
    // Arrange
    let run = run(
        &[0, 1],
        vec![point(
            1,
            vec![exiting(&[2], Vec::new()), run(&[], Vec::new())],
        )],
    );

    // Act
    let paths = RunPaths::new(&run).paths();

    // Assert
    assert_eq!(paths, vec![path(&[0, 2]), path(&[0, 1])]);
}

#[test]
fn paths_of_a_run_with_no_branch_are_the_run_alone() {
    // Arrange
    let run = run(&[0, 1], Vec::new());

    // Act
    let paths = RunPaths::new(&run).paths();

    // Assert
    assert_eq!(paths, vec![path(&[0, 1])]);
}

#[test]
fn paths_of_a_run_with_two_branch_points_take_a_branch_of_each() {
    // Arrange
    let run = run(
        &[0],
        vec![
            point(1, vec![run(&[1], Vec::new()), run(&[2], Vec::new())]),
            point(1, vec![run(&[3], Vec::new())]),
        ],
    );

    // Act
    let paths = RunPaths::new(&run).paths();

    // Assert
    assert_eq!(paths, vec![path(&[0, 1, 3]), path(&[0, 2, 3])]);
}

#[test]
fn paths_of_branch_points_with_a_run_between_keep_the_run_in_its_place() {
    // Arrange
    let run = run(
        &[0, 1],
        vec![
            point(1, vec![run(&[2], Vec::new()), run(&[3], Vec::new())]),
            point(2, vec![run(&[4], Vec::new())]),
        ],
    );

    // Act
    let paths = RunPaths::new(&run).paths();

    // Assert
    assert_eq!(paths, vec![path(&[0, 2, 1, 4]), path(&[0, 3, 1, 4])]);
}

#[test]
fn paths_of_forty_branch_points_in_sequence_keep_the_widest_alone() {
    // Arrange
    let points: Vec<Vec<PathRun>> = (0..40)
        .map(|at| point(0, vec![run(&[at % 3], Vec::new()), run(&[], Vec::new())]))
        .collect();
    let run = run(&[], points);

    // Act
    let paths = RunPaths::new(&run).paths();

    // Assert
    let widest: Vec<usize> = (0..40).map(|at| at % 3).collect();
    assert_eq!(paths, vec![path(&widest)]);
}

#[test]
fn paths_of_nested_branches_carry_every_run_above_them() {
    // Arrange
    let inner = run(
        &[1],
        vec![point(1, vec![run(&[2], Vec::new()), run(&[3], Vec::new())])],
    );
    let run = run(&[0], vec![point(1, vec![inner])]);

    // Act
    let paths = RunPaths::new(&run).paths();

    // Assert
    assert_eq!(paths, vec![path(&[0, 1, 2]), path(&[0, 1, 3])]);
}

#[test]
fn paths_written_within_a_wider_path_are_dropped() {
    // Arrange
    let run = run(
        &[0],
        vec![point(
            1,
            vec![run(&[1, 2], Vec::new()), run(&[1], Vec::new())],
        )],
    );

    // Act
    let paths = RunPaths::new(&run).paths();

    // Assert
    assert_eq!(paths, vec![path(&[0, 1, 2])]);
}
