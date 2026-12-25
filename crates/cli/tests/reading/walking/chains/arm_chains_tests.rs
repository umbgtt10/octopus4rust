// Copyright 2026 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the MIT License
// SPDX-License-Identifier: MIT

use octopus4rust::model::arm::Arm;
use octopus4rust_cli::reading::walking::chains::arm_chains::ArmChains;
use octopus4rust_cli::reading::walking::chains::chain_kind::ChainKind;

fn arms() -> Vec<Arm> {
    ["parts.store", "parts.clock", "log"]
        .iter()
        .map(|name| Arm {
            name: String::from(*name),
            contract: String::from("Door"),
        })
        .collect()
}

fn chain(names: &[&str]) -> Vec<String> {
    names.iter().map(|name| String::from(*name)).collect()
}

#[test]
fn kind_of_a_chain_below_an_arm_or_beside_every_arm_is_neither() {
    // Arrange
    let arms = arms();

    // Act
    let kinds = [
        ArmChains::new(&arms).kind(&chain(&["count"])),
        ArmChains::new(&arms).kind(&chain(&["parts", "count"])),
        ArmChains::new(&arms).kind(&chain(&["partsx"])),
    ];

    // Assert
    assert_eq!(
        kinds,
        [ChainKind::Neither, ChainKind::Neither, ChainKind::Neither]
    );
}

#[test]
fn kind_of_a_record_s_chain_is_the_arms_below_it() {
    // Arrange
    let arms = arms();

    // Act
    let kind = ArmChains::new(&arms).kind(&chain(&["parts"]));

    // Assert
    assert_eq!(kind, ChainKind::Record(vec![0, 1]));
}

#[test]
fn kind_of_an_arm_s_chain_is_that_arm() {
    // Arrange
    let arms = arms();

    // Act
    let kind = ArmChains::new(&arms).kind(&chain(&["parts", "clock"]));

    // Assert
    assert_eq!(kind, ChainKind::Arm(1));
}

#[test]
fn kind_of_self_itself_is_every_arm() {
    // Arrange
    let arms = arms();

    // Act
    let kind = ArmChains::new(&arms).kind(&[]);

    // Assert
    assert_eq!(kind, ChainKind::Record(vec![0, 1, 2]));
}
