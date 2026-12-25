// Copyright 2026 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the MIT License
// SPDX-License-Identifier: MIT

use octopus4rust_cli::reading::walking::effects::callee::Callee;

#[test]
fn name_of_a_method_is_its_name() {
    // Arrange & Act
    let name = Callee::Method(String::from("merge")).name();

    // Assert
    assert_eq!(name, "merge");
}

#[test]
fn name_of_a_path_joins_its_segments() {
    // Arrange & Act
    let name = Callee::Path(vec![String::from("external"), String::from("settle")]).name();

    // Assert
    assert_eq!(name, "external::settle");
}
