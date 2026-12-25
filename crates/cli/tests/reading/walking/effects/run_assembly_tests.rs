// Copyright 2026 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the MIT License
// SPDX-License-Identifier: MIT

use octopus4rust::model::access::Access;
use octopus4rust::model::arm_touch::ArmTouch;
use octopus4rust::model::helper_call::HelperCall;
use octopus4rust_cli::reading::walking::effects::path_run::PathRun;
use octopus4rust_cli::reading::walking::effects::run_assembly::RunAssembly;
use octopus4rust_cli::reading::walking::effects::step_effect::StepEffect;
use octopus4rust_cli::reading::walking::effects::walked_method::WalkedMethod;

fn written(arm: usize) -> ArmTouch {
    ArmTouch {
        arm,
        access: Access::Write,
    }
}

#[test]
fn added_effects_join_their_touches_and_name_each_call_once() {
    // Arrange
    let mut assembly = RunAssembly::default();

    // Act
    assembly.added(StepEffect {
        touches: vec![written(0)],
        calls: vec![String::from("helper")],
        ..StepEffect::default()
    });
    assembly.added(StepEffect {
        touches: vec![written(2)],
        calls: vec![String::from("helper"), String::from("other")],
        unresolved: vec![String::from("drop")],
        ..StepEffect::default()
    });
    let walked = assembly.finished(false);

    // Assert
    assert_eq!(walked.run.touches, vec![written(0), written(2)]);
    assert_eq!(
        walked.calls,
        vec![String::from("helper"), String::from("other")]
    );
    assert_eq!(walked.unresolved, vec![String::from("drop")]);
}

#[test]
fn added_effects_keep_the_helpers_each_names() {
    // Arrange
    let mut assembly = RunAssembly::default();
    let helper = HelperCall {
        callee: String::from("apply"),
        given: vec![0, 1],
        touched: vec![1],
    };

    // Act
    assembly.added(StepEffect {
        helpers: vec![helper.clone()],
        ..StepEffect::default()
    });
    let walked = assembly.finished(false);

    // Assert
    assert_eq!(walked.helpers, vec![helper]);
}

#[test]
fn added_followed_run_of_one_path_joins_its_touches_to_the_run() {
    // Arrange
    let mut assembly = RunAssembly::default();

    // Act
    assembly.added(StepEffect {
        touches: vec![written(0)],
        ..StepEffect::default()
    });
    assembly.added(StepEffect {
        followed: Some(vec![PathRun {
            touches: vec![written(1)],
            ..PathRun::default()
        }]),
        ..StepEffect::default()
    });
    assembly.added(StepEffect {
        touches: vec![written(2)],
        ..StepEffect::default()
    });
    let walked = assembly.finished(false);

    // Assert
    assert_eq!(
        walked.run,
        PathRun {
            touches: vec![written(0), written(1), written(2)],
            ..PathRun::default()
        }
    );
}

#[test]
fn added_followed_runs_branch_after_the_touches_so_far() {
    // Arrange
    let mut assembly = RunAssembly::default();

    // Act
    assembly.added(StepEffect {
        touches: vec![written(0)],
        followed: Some(vec![
            PathRun {
                touches: vec![written(1)],
                ..PathRun::default()
            },
            PathRun {
                touches: vec![written(2)],
                ..PathRun::default()
            },
        ]),
        ..StepEffect::default()
    });
    let walked = assembly.finished(false);

    // Assert
    assert_eq!(
        walked.run.branches,
        vec![vec![
            PathRun {
                touches: vec![written(1)],
                from: 1,
                ..PathRun::default()
            },
            PathRun {
                touches: vec![written(2)],
                from: 1,
                ..PathRun::default()
            },
        ]]
    );
}

#[test]
fn branched_methods_attach_after_the_touches_so_far_with_their_calls() {
    // Arrange
    let mut assembly = RunAssembly::default();
    assembly.added(StepEffect {
        touches: vec![written(0)],
        ..StepEffect::default()
    });

    // Act
    assembly.branched(vec![WalkedMethod {
        run: PathRun {
            touches: vec![written(2)],
            exited: true,
            ..PathRun::default()
        },
        calls: vec![String::from("helper")],
        unresolved: vec![String::from("drop")],
        helpers: Vec::new(),
    }]);
    let walked = assembly.finished(false);

    // Assert
    assert_eq!(
        walked.run.branches,
        vec![vec![PathRun {
            touches: vec![written(2)],
            from: 1,
            exited: true,
            ..PathRun::default()
        }]]
    );
    assert_eq!(walked.calls, vec![String::from("helper")]);
    assert_eq!(walked.unresolved, vec![String::from("drop")]);
}

#[test]
fn branched_methods_keep_the_helpers_each_names() {
    // Arrange
    let mut assembly = RunAssembly::default();
    let helper = HelperCall {
        callee: String::from("apply"),
        given: vec![0, 1],
        touched: vec![0],
    };

    // Act
    assembly.branched(vec![
        WalkedMethod {
            helpers: vec![helper.clone()],
            ..WalkedMethod::default()
        },
        WalkedMethod::default(),
    ]);
    let walked = assembly.finished(false);

    // Assert
    assert_eq!(walked.helpers, vec![helper]);
}

#[test]
fn finished_marks_the_run_exited() {
    // Arrange
    let assembly = RunAssembly::default();

    // Act
    let walked = assembly.finished(true);

    // Assert
    assert!(walked.run.exited);
}
