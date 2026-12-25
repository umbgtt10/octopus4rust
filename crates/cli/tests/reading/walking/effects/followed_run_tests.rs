// Copyright 2026 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the MIT License
// SPDX-License-Identifier: MIT

use octopus4rust::model::access::Access;
use octopus4rust::model::arm_touch::ArmTouch;
use octopus4rust::model::helper_call::HelperCall;
use octopus4rust_cli::reading::walking::effects::followed_run::FollowedRun;
use octopus4rust_cli::reading::walking::effects::path_run::PathRun;
use octopus4rust_cli::reading::walking::effects::step_effect::StepEffect;
use octopus4rust_cli::reading::walking::effects::walked_method::WalkedMethod;

fn written(arm: usize) -> ArmTouch {
    ArmTouch {
        arm,
        access: Access::Write,
    }
}

#[test]
fn effect_of_a_walked_callee_hands_over_each_of_its_paths_its_unresolved_and_the_calls_given() {
    // Arrange
    let walked = WalkedMethod {
        run: PathRun {
            touches: vec![written(0)],
            branches: vec![vec![
                PathRun {
                    touches: vec![written(1)],
                    from: 1,
                    ..PathRun::default()
                },
                PathRun {
                    from: 1,
                    ..PathRun::default()
                },
            ]],
            ..PathRun::default()
        },
        calls: vec![String::from("inner")],
        unresolved: vec![String::from("external::settle")],
        helpers: Vec::new(),
    };

    // Act
    let effect = FollowedRun::new(walked).effect(vec![String::from("helper")]);

    // Assert
    assert_eq!(
        effect,
        StepEffect {
            touches: Vec::new(),
            followed: Some(vec![
                PathRun {
                    touches: vec![written(0), written(1)],
                    ..PathRun::default()
                },
                PathRun {
                    touches: vec![written(0)],
                    ..PathRun::default()
                },
            ]),
            calls: vec![String::from("helper")],
            unresolved: vec![String::from("external::settle")],
            helpers: Vec::new(),
        }
    );
}

#[test]
fn handed_of_a_walked_callee_names_it_with_the_arms_given_and_touched_less_its_own_helpers() {
    // Arrange
    let walked = WalkedMethod {
        run: PathRun {
            touches: vec![written(1)],
            branches: vec![vec![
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
            ]],
            ..PathRun::default()
        },
        calls: Vec::new(),
        unresolved: vec![String::from("external::settle")],
        helpers: vec![HelperCall {
            callee: String::from("inner"),
            given: vec![1, 2],
            touched: vec![2],
        }],
    };

    // Act
    let effect = FollowedRun::new(walked).handed(String::from("apply"), vec![0, 1, 2]);

    // Assert
    assert_eq!(
        effect,
        StepEffect {
            touches: Vec::new(),
            followed: Some(vec![
                PathRun {
                    touches: vec![written(1), written(1)],
                    ..PathRun::default()
                },
                PathRun {
                    touches: vec![written(1), written(2)],
                    ..PathRun::default()
                },
            ]),
            calls: Vec::new(),
            unresolved: vec![String::from("external::settle")],
            helpers: vec![HelperCall {
                callee: String::from("apply"),
                given: vec![0, 1, 2],
                touched: vec![1, 2],
            }],
        }
    );
}
