// Copyright 2026 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the MIT License
// SPDX-License-Identifier: MIT

use octopus4rust_cli::reading::index::workspace_index::WorkspaceIndex;
use octopus4rust_cli::reading::sources::parsed_source::ParsedSource;
use octopus4rust_cli::reading::types::type_reading::TypeReading;
use octopus4rust_cli::reading::types::type_shape::TypeShape;
use std::collections::BTreeMap;
use syn::Type;
use syn::parse_file;
use syn::parse_str;

const SOURCE: &str = "pub trait Store { fn get(&self) -> u32; }\npub trait Marker {}\npub struct Parts { pub store: u32 }";

fn shape(ty: &str, bounds: &[(&str, &[&str])]) -> TypeShape {
    let index = WorkspaceIndex::new(&[ParsedSource {
        path: String::from("src/lib.rs"),
        member: 0,
        syntax: parse_file(SOURCE).expect("the case parses"),
    }]);
    let bounds: BTreeMap<String, Vec<String>> = bounds
        .iter()
        .map(|(name, traits)| {
            (
                String::from(*name),
                traits.iter().map(|each| String::from(*each)).collect(),
            )
        })
        .collect();
    let ty: Type = parse_str(ty).expect("the type parses");
    TypeReading::new(&index, &bounds, 0).shape(&ty)
}

#[test]
fn shape_of_a_borrowed_trait_object_is_its_trait() {
    // Arrange & Act
    let shape = shape("&'a mut dyn Store", &[]);

    // Assert
    assert_eq!(shape, TypeShape::Trait(String::from("Store")));
}

#[test]
fn shape_of_a_boxed_trait_object_is_its_trait_whatever_its_markers() {
    // Arrange & Act
    let shape = shape("Box<dyn Send + Store>", &[]);

    // Assert
    assert_eq!(shape, TypeShape::Trait(String::from("Store")));
}

#[test]
fn shape_of_a_parameter_bounded_by_a_trait_is_that_trait() {
    // Arrange & Act
    let shape = shape("S", &[("S", &["Clone", "Store"])]);

    // Assert
    assert_eq!(shape, TypeShape::Trait(String::from("Store")));
}

#[test]
fn shape_of_a_parameter_bounded_only_by_markers_is_data() {
    // Arrange & Act
    let shape = shape("S", &[("S", &["Clone", "Debug", "Marker"])]);

    // Assert
    assert_eq!(shape, TypeShape::Data);
}

#[test]
fn shape_of_a_parenthesised_trait_object_is_its_trait() {
    // Arrange & Act
    let shape = shape("Box<(dyn Store)>", &[]);

    // Assert
    assert_eq!(shape, TypeShape::Trait(String::from("Store")));
}

#[test]
fn shape_of_a_qualified_path_is_data() {
    // Arrange & Act
    let shape = shape("<Hub as Shown>::Item", &[]);

    // Assert
    assert_eq!(shape, TypeShape::Data);
}

#[test]
fn shape_of_a_trait_object_behind_wrappers_is_its_trait() {
    // Arrange & Act
    let shape = shape("Option<Arc<Mutex<dyn Store>>>", &[]);

    // Assert
    assert_eq!(shape, TypeShape::Trait(String::from("Store")));
}

#[test]
fn shape_of_a_trait_object_led_by_a_lifetime_is_its_trait() {
    // Arrange & Act
    let shape = shape("Box<dyn 'static + Store>", &[]);

    // Assert
    assert_eq!(shape, TypeShape::Trait(String::from("Store")));
}

#[test]
fn shape_of_a_workspace_struct_is_that_struct() {
    // Arrange & Act
    let shape = shape("&'a mut Parts", &[]);

    // Assert
    assert_eq!(shape, TypeShape::Struct(String::from("Parts")));
}

#[test]
fn shape_of_a_wrapper_unwraps_its_first_type_argument_past_a_lifetime() {
    // Arrange & Act
    let shape = shape("Cell<'a, Box<dyn Store>>", &[]);

    // Assert
    assert_eq!(shape, TypeShape::Trait(String::from("Store")));
}

#[test]
fn shape_of_a_wrapper_without_argument_is_data() {
    // Arrange & Act
    let shape = shape("Rc", &[]);

    // Assert
    assert_eq!(shape, TypeShape::Data);
}

#[test]
fn shape_of_an_impl_trait_is_its_trait() {
    // Arrange & Act
    let shape = shape("impl Store", &[]);

    // Assert
    assert_eq!(shape, TypeShape::Trait(String::from("Store")));
}

#[test]
fn shape_of_an_outside_trait_object_is_that_trait() {
    // Arrange & Act
    let shape = shape("Box<dyn Fn(u32) -> u32>", &[]);

    // Assert
    assert_eq!(shape, TypeShape::Trait(String::from("Fn")));
}

#[test]
fn shape_of_plain_data_is_data() {
    // Arrange & Act
    let shapes: Vec<TypeShape> = ["u32", "Vec<u8>", "(u32, u64)", "[u8; 4]"]
        .iter()
        .map(|ty| shape(ty, &[]))
        .collect();

    // Assert
    assert_eq!(shapes, vec![TypeShape::Data; 4]);
}
