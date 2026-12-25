// Copyright 2026 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the MIT License
// SPDX-License-Identifier: MIT

use octopus4rust::edits::arm_lookup::ArmLookup;
use octopus4rust::edits::edit_failure::EditFailure;
use octopus4rust::model::arm::Arm;

fn arms() -> Vec<Arm> {
    ["store", "clock"]
        .iter()
        .map(|name| Arm {
            name: String::from(*name),
            contract: String::from("Door"),
        })
        .collect()
}

#[test]
fn index_of_an_arm_held_is_its_place() {
    // Arrange
    let arms = arms();

    // Act
    let index = ArmLookup::new(&arms).index("clock");

    // Assert
    assert_eq!(index, Ok(1));
}

#[test]
fn index_of_an_arm_not_held_fails_naming_it() {
    // Arrange
    let arms = arms();

    // Act
    let index = ArmLookup::new(&arms).index("log");

    // Assert
    assert_eq!(
        index,
        Err(EditFailure::UnknownArm {
            name: String::from("log")
        })
    );
}
