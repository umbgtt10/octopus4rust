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
fn paths_of_a_run_with_branches_are_the_run_joined_with_each_branch() {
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
    assert_eq!(paths, vec![path(&[0, 1]), path(&[0, 2]), path(&[0, 3])]);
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
