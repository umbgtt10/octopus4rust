// Copyright 2026 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the MIT License
// SPDX-License-Identifier: MIT

use octopus4rust_cli::reading::walking::effects::body_frame::BodyFrame;
use octopus4rust_cli::reading::walking::effects::own_calls::OwnCalls;
use std::collections::BTreeSet;

fn frame() -> BodyFrame {
    BodyFrame {
        arms: Vec::new(),
        own: BTreeSet::from([String::from("helper")]),
        member: 0,
        self_type: String::from("Hub"),
    }
}

fn names(names: &[&str]) -> Vec<String> {
    names.iter().map(|name| String::from(*name)).collect()
}

#[test]
fn method_on_anything_but_self_or_unknown_is_none() {
    // Arrange
    let frame = frame();
    let calls = OwnCalls::new(&frame);

    // Act
    let on_arm = calls.method(&names(&["log"]), "helper");
    let unknown = calls.method(&[], "missing");

    // Assert
    assert_eq!(on_arm, None);
    assert_eq!(unknown, None);
}

#[test]
fn method_on_self_naming_an_own_method_is_its_name() {
    // Arrange
    let frame = frame();

    // Act
    let name = OwnCalls::new(&frame).method(&[], "helper");

    // Assert
    assert_eq!(name, Some(String::from("helper")));
}

#[test]
fn path_of_anything_else_is_none() {
    // Arrange
    let frame = frame();
    let calls = OwnCalls::new(&frame);

    // Act
    let other = calls.path(&names(&["Other", "helper"]));
    let bare = calls.path(&names(&["helper"]));
    let unknown = calls.path(&names(&["Self", "missing"]));

    // Assert
    assert_eq!((other, bare, unknown), (None, None, None));
}

#[test]
fn path_of_self_or_the_body_naming_an_own_method_is_its_name() {
    // Arrange
    let frame = frame();
    let calls = OwnCalls::new(&frame);

    // Act
    let through_self = calls.path(&names(&["Self", "helper"]));
    let through_type = calls.path(&names(&["Hub", "helper"]));

    // Assert
    assert_eq!(through_self, Some(String::from("helper")));
    assert_eq!(through_type, Some(String::from("helper")));
}
