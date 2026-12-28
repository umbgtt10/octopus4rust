// Copyright 2026 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the MIT License
// SPDX-License-Identifier: MIT

use octopus4rust::model::access::Access;
use octopus4rust::model::arm::Arm;
use octopus4rust::model::arm_touch::ArmTouch;
use octopus4rust::model::helper_call::HelperCall;
use octopus4rust_cli::reading::index::workspace_index::WorkspaceIndex;
use octopus4rust_cli::reading::sources::parsed_source::ParsedSource;
use octopus4rust_cli::reading::walking::chains::argument::Argument;
use octopus4rust_cli::reading::walking::effects::body_frame::BodyFrame;
use octopus4rust_cli::reading::walking::effects::path_run::PathRun;
use octopus4rust_cli::reading::walking::effects::step_effect::StepEffect;
use octopus4rust_cli::reading::walking::effects::step_reading::StepReading;
use octopus4rust_cli::reading::walking::effects::walked_method::WalkedMethod;
use octopus4rust_cli::reading::walking::steps::step::Step;
use octopus4rust_cli::reading::walking::steps::step_run::StepRun;
use std::collections::BTreeSet;
use syn::parse_file;

const SOURCE: &str = r"
pub trait Store { fn put(&mut self, value: u32); }
pub trait Clock { fn tick(&mut self); }
pub struct Parts { pub store: Box<dyn Store>, pub clock: Box<dyn Clock> }
fn settle(parts: &mut Parts) { parts.store.put(1); parts.clock.tick(); }
impl Hub { fn note(&mut self) { self.log.put(1); } }
";

fn frame() -> BodyFrame {
    BodyFrame {
        arms: [
            ("parts.store", "Store"),
            ("parts.clock", "Clock"),
            ("log", "Store"),
        ]
        .iter()
        .map(|(name, contract)| Arm {
            name: String::from(*name),
            contract: String::from(*contract),
        })
        .collect(),
        own: BTreeSet::from([String::from("helper"), String::from("note")]),
        member: 0,
        self_type: String::from("Hub"),
    }
}

fn index() -> WorkspaceIndex {
    WorkspaceIndex::new(&[ParsedSource {
        path: String::from("src/lib.rs"),
        member: 0,
        syntax: parse_file(SOURCE).expect("the case parses"),
    }])
}

fn method(receiver: &[&str], method: &str, arguments: Vec<Argument>) -> Step {
    Step::Method {
        receiver: Some(names(receiver)),
        method: String::from(method),
        arguments,
    }
}

fn names(names: &[&str]) -> Vec<String> {
    names.iter().map(|name| String::from(*name)).collect()
}

fn parts() -> Argument {
    Argument {
        chain: Some(names(&["parts"])),
        shared: false,
    }
}

fn written(arm: usize) -> ArmTouch {
    ArmTouch {
        arm,
        access: Access::Write,
    }
}

#[test]
fn effect_of_a_call_to_an_own_method_at_the_deepest_names_it_only() {
    // Arrange
    let index = index();
    let frame = frame();

    // Act
    let effect = StepReading::new(&index, &frame, 4).effect(&method(&[], "note", Vec::new()));

    // Assert
    assert_eq!(
        effect,
        StepEffect {
            calls: vec![String::from("note")],
            ..StepEffect::default()
        }
    );
}

#[test]
fn effect_of_a_call_to_an_own_method_names_it() {
    // Arrange
    let index = index();
    let frame = frame();
    let reading = StepReading::new(&index, &frame, 0);

    // Act
    let by_method = reading.effect(&method(&[], "helper", Vec::new()));
    let by_path = reading.effect(&Step::Call {
        segments: names(&["Self", "helper"]),
        arguments: Vec::new(),
    });

    // Assert
    let named = StepEffect {
        calls: vec![String::from("helper")],
        ..StepEffect::default()
    };
    assert_eq!(by_method, named);
    assert_eq!(by_path, named);
}

#[test]
fn effect_of_a_call_to_an_own_method_of_the_crate_follows_its_paths() {
    // Arrange
    let index = index();
    let frame = frame();

    // Act
    let effect = StepReading::new(&index, &frame, 0).effect(&method(&[], "note", Vec::new()));

    // Assert
    assert_eq!(
        effect,
        StepEffect {
            followed: Some(vec![PathRun {
                touches: vec![written(2)],
                ..PathRun::default()
            }]),
            calls: vec![String::from("note")],
            ..StepEffect::default()
        }
    );
}

#[test]
fn effect_of_a_method_call_on_an_arm_touches_it_by_its_access() {
    // Arrange
    let index = index();
    let frame = frame();

    // Act
    let effect = StepReading::new(&index, &frame, 0).effect(&method(&["log"], "put", Vec::new()));

    // Assert
    assert_eq!(
        effect,
        StepEffect {
            touches: vec![written(2)],
            ..StepEffect::default()
        }
    );
}

#[test]
fn effect_of_a_record_handed_outside_writes_its_arms_and_names_the_callee() {
    // Arrange
    let index = index();
    let frame = frame();

    // Act
    let effect = StepReading::new(&index, &frame, 0).effect(&Step::Call {
        segments: names(&["external", "settle"]),
        arguments: vec![parts()],
    });

    // Assert
    assert_eq!(
        effect,
        StepEffect {
            touches: vec![written(0), written(1)],
            unresolved: vec![String::from("external::settle")],
            ..StepEffect::default()
        }
    );
}

#[test]
fn effect_of_a_record_handed_to_a_function_of_the_crate_follows_it() {
    // Arrange
    let index = index();
    let frame = frame();

    // Act
    let effect = StepReading::new(&index, &frame, 0).effect(&Step::Call {
        segments: names(&["settle"]),
        arguments: vec![parts()],
    });

    // Assert
    assert_eq!(
        effect,
        StepEffect {
            followed: Some(vec![PathRun {
                touches: vec![written(0), written(1)],
                ..PathRun::default()
            }]),
            helpers: vec![HelperCall {
                callee: String::from("settle"),
                given: vec![0, 1],
                touched: vec![0, 1],
            }],
            ..StepEffect::default()
        }
    );
}

#[test]
fn effect_of_a_record_lent_by_shared_borrow_outside_reads_its_arms_and_names_the_callee() {
    // Arrange
    let index = index();
    let frame = frame();

    // Act
    let effect = StepReading::new(&index, &frame, 0).effect(&Step::Call {
        segments: names(&["external", "settle"]),
        arguments: vec![Argument {
            chain: Some(names(&["parts"])),
            shared: true,
        }],
    });

    // Assert
    assert_eq!(
        effect,
        StepEffect {
            touches: vec![
                ArmTouch {
                    arm: 0,
                    access: Access::Read
                },
                ArmTouch {
                    arm: 1,
                    access: Access::Read
                }
            ],
            unresolved: vec![String::from("external::settle")],
            ..StepEffect::default()
        }
    );
}

#[test]
fn read_of_a_run_attaches_its_branches_after_the_touches_of_the_steps_before() {
    // Arrange
    let index = index();
    let frame = frame();
    let run = StepRun {
        steps: vec![method(&["log"], "put", Vec::new())],
        branches: vec![vec![StepRun {
            steps: vec![method(&["parts", "clock"], "tick", Vec::new())],
            from: 1,
            exited: true,
            ..StepRun::default()
        }]],
        ..StepRun::default()
    };

    // Act
    let walked = StepReading::new(&index, &frame, 0).read(&run);

    // Assert
    assert_eq!(
        walked,
        WalkedMethod {
            run: PathRun {
                touches: vec![written(2)],
                branches: vec![vec![PathRun {
                    touches: vec![written(1)],
                    from: 1,
                    exited: true,
                    ..PathRun::default()
                }]],
                ..PathRun::default()
            },
            ..WalkedMethod::default()
        }
    );
}

#[test]
fn read_of_a_run_keeps_its_exit() {
    // Arrange
    let index = index();
    let frame = frame();
    let run = StepRun {
        exited: true,
        ..StepRun::default()
    };

    // Act
    let walked = StepReading::new(&index, &frame, 0).read(&run);

    // Assert
    assert!(walked.run.exited);
}
