// Copyright 2026 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the MIT License
// SPDX-License-Identifier: MIT

use octopus4rust_cli::reading::index::type_name::TypeName;
use syn::Type;
use syn::parse_str;

fn named(text: &str) -> Option<String> {
    let ty: Type = parse_str(text).expect("the type parses");
    TypeName::new(&ty).named()
}

#[test]
fn named_of_a_path_is_its_last_segment() {
    // Arrange & Act
    let name = named("crate::hub::Hub");

    // Assert
    assert_eq!(name, Some(String::from("Hub")));
}

#[test]
fn named_of_a_reference_is_the_name_inside() {
    // Arrange & Act
    let name = named("&mut Hub");

    // Assert
    assert_eq!(name, Some(String::from("Hub")));
}

#[test]
fn named_of_another_type_is_none() {
    // Arrange & Act
    let name = named("(u8, u8)");

    // Assert
    assert_eq!(name, None);
}
