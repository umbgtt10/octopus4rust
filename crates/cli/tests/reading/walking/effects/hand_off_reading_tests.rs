// Copyright 2026 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the MIT License
// SPDX-License-Identifier: MIT

use octopus4rust::model::access::Access;
use octopus4rust::model::arm::Arm;
use octopus4rust::model::arm_touch::ArmTouch;
use octopus4rust_cli::reading::walking::chains::argument::Argument;
use octopus4rust_cli::reading::walking::effects::hand_off::HandOff;
use octopus4rust_cli::reading::walking::effects::hand_off_reading::HandOffReading;

fn argument(chain: Option<&[&str]>, shared: bool) -> Argument {
    Argument {
        chain: chain.map(|chain| chain.iter().map(|name| String::from(*name)).collect()),
        shared,
    }
}

fn read(arguments: &[Argument]) -> HandOff {
    let arms: Vec<Arm> = [
        ("parts.store", "Store"),
        ("parts.clock", "Clock"),
        ("log", "Store"),
    ]
    .iter()
    .map(|(name, contract)| Arm {
        name: String::from(*name),
        contract: String::from(*contract),
    })
    .collect();
    HandOffReading::new(&arms).read(arguments)
}

#[test]
fn read_of_a_record_lent_by_shared_borrow_borrows_every_arm_below_it() {
    // Arrange & Act
    let hand_off = read(&[argument(Some(&["parts"]), true)]);

    // Assert
    assert_eq!(hand_off, HandOff::Borrowed(vec![0, 1]));
}

#[test]
fn read_of_a_record_shares_every_arm_below_it() {
    // Arrange & Act
    let hand_off = read(&[argument(Some(&["parts"]), false)]);

    // Assert
    assert_eq!(hand_off, HandOff::Shared(vec![0, 1]));
}

#[test]
fn read_of_arguments_naming_no_arm_is_nothing() {
    // Arrange & Act
    let hand_off = read(&[argument(None, false), argument(Some(&["count"]), true)]);

    // Assert
    assert_eq!(hand_off, HandOff::Nothing);
}

#[test]
fn read_of_one_arm_lent_by_shared_borrow_reads_it() {
    // Arrange & Act
    let hand_off = read(&[argument(None, false), argument(Some(&["log"]), true)]);

    // Assert
    assert_eq!(
        hand_off,
        HandOff::Lent(ArmTouch {
            arm: 2,
            access: Access::Read
        })
    );
}

#[test]
fn read_of_one_arm_lent_otherwise_writes_it() {
    // Arrange & Act
    let hand_off = read(&[argument(Some(&["log"]), false)]);

    // Assert
    assert_eq!(
        hand_off,
        HandOff::Lent(ArmTouch {
            arm: 2,
            access: Access::Write
        })
    );
}

#[test]
fn read_of_two_arms_lent_by_shared_borrow_borrows_them() {
    // Arrange & Act
    let hand_off = read(&[
        argument(Some(&["log"]), true),
        argument(Some(&["parts", "store"]), true),
    ]);

    // Assert
    assert_eq!(hand_off, HandOff::Borrowed(vec![2, 0]));
}

#[test]
fn read_of_two_arms_shares_them() {
    // Arrange & Act
    let hand_off = read(&[
        argument(Some(&["log"]), true),
        argument(Some(&["parts", "store"]), false),
    ]);

    // Assert
    assert_eq!(hand_off, HandOff::Shared(vec![2, 0]));
}
