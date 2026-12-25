// Copyright 2026 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the MIT License
// SPDX-License-Identifier: MIT

use octopus4rust_cli::reading::index::workspace_index::WorkspaceIndex;
use octopus4rust_cli::reading::sources::parsed_source::ParsedSource;
use octopus4rust_cli::reading::types::contract_naming::ContractNaming;
use octopus4rust_cli::reading::types::type_shape::TypeShape;
use syn::parse_file;

fn index() -> WorkspaceIndex {
    WorkspaceIndex::new(&[ParsedSource {
        path: String::from("src/lib.rs"),
        member: 0,
        syntax: parse_file("pub trait Store { fn get(&self) -> u32; }\npub trait Marker {}\npub trait Tagged: Store {}")
            .expect("the case parses"),
    }])
}

fn names(names: &[&str]) -> Vec<String> {
    names.iter().map(|name| String::from(*name)).collect()
}

#[test]
fn first_of_markers_alone_is_data() {
    // Arrange
    let index = index();

    // Act
    let shape = ContractNaming::new(&index).first(names(&["Send", "Marker"]));

    // Assert
    assert_eq!(shape, TypeShape::Data);
}

#[test]
fn first_of_names_skips_markers_to_the_first_contract() {
    // Arrange
    let index = index();

    // Act
    let shape = ContractNaming::new(&index).first(names(&["Send", "Marker", "Store", "Tagged"]));

    // Assert
    assert_eq!(shape, TypeShape::Trait(String::from("Store")));
}

#[test]
fn marker_of_a_standard_or_empty_workspace_trait_holds_and_of_any_other_does_not() {
    // Arrange
    let index = index();
    let naming = ContractNaming::new(&index);

    // Act
    let markers: Vec<bool> = ["Send", "Marker", "Store", "Tagged", "Iterator"]
        .iter()
        .map(|name| naming.marker(name))
        .collect();

    // Assert
    assert_eq!(markers, vec![true, true, false, false, false]);
}
