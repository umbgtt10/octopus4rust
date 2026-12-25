// Copyright 2026 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the MIT License
// SPDX-License-Identifier: MIT

use octopus4rust::model::access::Access;
use octopus4rust::model::arm::Arm;
use octopus4rust::model::arm_touch::ArmTouch;
use octopus4rust_cli::reading::index::workspace_index::WorkspaceIndex;
use octopus4rust_cli::reading::sources::parsed_source::ParsedSource;
use octopus4rust_cli::reading::walking::effects::arm_touching::ArmTouching;
use octopus4rust_cli::reading::walking::effects::body_frame::BodyFrame;
use std::collections::BTreeSet;
use syn::parse_file;

const SOURCE: &str = r"
pub trait Store { fn put(&mut self, value: u32); fn get(&self) -> u32; }
";

fn frame() -> BodyFrame {
    BodyFrame {
        arms: [("parts.store", "Store"), ("log", "Store")]
            .iter()
            .map(|(name, contract)| Arm {
                name: String::from(*name),
                contract: String::from(*contract),
            })
            .collect(),
        own: BTreeSet::new(),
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

fn names(names: &[&str]) -> Vec<String> {
    names.iter().map(|name| String::from(*name)).collect()
}

#[test]
fn touch_of_a_call_on_an_arm_reads_its_access() {
    // Arrange
    let index = index();
    let frame = frame();
    let touching = ArmTouching::new(&index, &frame);

    // Act
    let touches = [
        touching.touch(&names(&["parts", "store"]), "put"),
        touching.touch(&names(&["log"]), "get"),
    ];

    // Assert
    assert_eq!(
        touches,
        [
            Some(ArmTouch {
                arm: 0,
                access: Access::Write,
            }),
            Some(ArmTouch {
                arm: 1,
                access: Access::Read,
            }),
        ]
    );
}

#[test]
fn touch_of_a_call_on_no_arm_is_none() {
    // Arrange
    let index = index();
    let frame = frame();
    let touching = ArmTouching::new(&index, &frame);

    // Act
    let touches = [
        touching.touch(&names(&["parts"]), "put"),
        touching.touch(&names(&["count"]), "get"),
    ];

    // Assert
    assert_eq!(touches, [None, None]);
}
