// Copyright 2026 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the MIT License
// SPDX-License-Identifier: MIT

use octopus4rust::model::receiver::Receiver;
use octopus4rust_cli::reading::index::indexed_items::IndexedItems;
use octopus4rust_cli::reading::index::item_collector::ItemCollector;
use std::collections::BTreeMap;
use syn::parse_file;

fn items(text: &str) -> IndexedItems {
    ItemCollector::new(String::from("one/src/lib.rs"), 2)
        .items(&parse_file(text).expect("the case parses"))
}

#[test]
fn items_of_a_file_give_a_struct_the_bounds_of_its_parameters_and_where_clause() {
    // Arrange
    let text = "pub struct Hub<S: Store + Send, C> where C: Clock { store: S, clock: C }";

    // Act
    let items = items(text);

    // Assert
    let expected: BTreeMap<String, Vec<String>> = BTreeMap::from([
        (String::from("C"), vec![String::from("Clock")]),
        (
            String::from("S"),
            vec![String::from("Store"), String::from("Send")],
        ),
    ]);
    assert_eq!(items.structs[0].bounds, expected);
}

#[test]
fn items_of_a_file_give_each_impl_its_type_trait_and_methods() {
    // Arrange
    let text = "impl Hub { fn one(&self) {} }\nimpl<T> Shown for Hub<T> { fn show(&self) {} fn hide(&self) {} }";

    // Act
    let items = items(text);

    // Assert
    let shapes: Vec<(&str, Option<&str>, usize)> = items
        .impls
        .iter()
        .map(|entry| {
            (
                entry.self_type.as_str(),
                entry.trait_name.as_deref(),
                entry.methods.len(),
            )
        })
        .collect();
    assert_eq!(shapes, vec![("Hub", None, 1), ("Hub", Some("Shown"), 2)]);
    assert_eq!(items.impls[0].path, "one/src/lib.rs");
}

#[test]
fn items_of_a_file_give_each_struct_its_fields_line_and_place() {
    // Arrange
    let text = "pub struct Other;\n\npub struct Hub {\n    pub store: u32,\n    count: u64,\n}\n";

    // Act
    let items = items(text);

    // Assert
    let hub = &items.structs[1];
    assert_eq!(hub.name, "Hub");
    assert_eq!(hub.path, "one/src/lib.rs");
    assert_eq!(hub.member, 2);
    assert_eq!(hub.line, 3);
    let fields: Vec<(&str, bool)> = hub
        .fields
        .iter()
        .map(|field| (field.name.as_str(), field.public))
        .collect();
    assert_eq!(fields, vec![("store", true), ("count", false)]);
}

#[test]
fn items_of_a_file_give_each_trait_its_receivers_and_supertraits() {
    // Arrange
    let text = "pub trait Store: Reader + Send {\n    fn put(&mut self, value: u32);\n    fn get(&self) -> u32;\n    fn made() -> Self;\n}";

    // Act
    let items = items(text);

    // Assert
    let store = &items.traits[0];
    assert_eq!(store.name, "Store");
    assert_eq!(store.member, 2);
    assert_eq!(
        store.methods,
        BTreeMap::from([
            (String::from("get"), Receiver::Borrowed),
            (String::from("made"), Receiver::Absent),
            (String::from("put"), Receiver::Mutable),
        ])
    );
    assert_eq!(
        store.supertraits,
        vec![String::from("Reader"), String::from("Send")]
    );
}

#[test]
fn items_of_a_file_keep_only_the_functions_of_an_impl_and_a_trait() {
    // Arrange
    let text = "pub trait Store { type Item; const N: u8; fn get(&self); }\nimpl Hub { const N: u8 = 1; fn a(&self) {} }";

    // Act
    let items = items(text);

    // Assert
    let trait_methods: Vec<&String> = items.traits[0].methods.keys().collect();
    let impl_methods: Vec<String> = items.impls[0]
        .methods
        .iter()
        .map(|function| function.sig.ident.to_string())
        .collect();
    assert_eq!(trait_methods, vec!["get"]);
    assert_eq!(impl_methods, vec![String::from("a")]);
}

#[test]
fn items_of_a_file_leave_lifetimes_and_maybe_bounds_out_of_a_struct_s_bounds() {
    // Arrange
    let text =
        "pub struct Holder<'a, T: 'a + ?Sized + Store> where 'a: 'a, T: Clock { value: &'a T }";

    // Act
    let items = items(text);

    // Assert
    let expected: BTreeMap<String, Vec<String>> = BTreeMap::from([(
        String::from("T"),
        vec![String::from("Store"), String::from("Clock")],
    )]);
    assert_eq!(items.structs[0].bounds, expected);
}

#[test]
fn items_of_a_file_leave_out_test_structs_and_traits() {
    // Arrange
    let text = "#[cfg(test)]\npub struct Fake { store: u32 }\n#[cfg(test)]\npub trait Faked { fn fake(&self); }";

    // Act
    let items = items(text);

    // Assert
    assert!(items.structs.is_empty());
    assert!(items.traits.is_empty());
}

#[test]
fn items_of_a_file_list_its_free_functions() {
    // Arrange
    let text = "fn settle(value: u32) {}\npub fn other() {}";

    // Act
    let items = items(text);

    // Assert
    let names: Vec<&str> = items
        .functions
        .iter()
        .map(|entry| entry.name.as_str())
        .collect();
    assert_eq!(names, vec!["settle", "other"]);
}

#[test]
fn items_of_a_file_look_into_inline_modules_but_leave_out_test_ones() {
    // Arrange
    let text = "mod inner { pub struct Kept; }\n#[cfg(test)]\nmod tests { pub struct Dropped; fn helper() {} }\n#[cfg(test)]\nfn alone() {}";

    // Act
    let items = items(text);

    // Assert
    let names: Vec<&str> = items
        .structs
        .iter()
        .map(|entry| entry.name.as_str())
        .collect();
    assert_eq!(names, vec!["Kept"]);
    assert!(items.functions.is_empty());
}

#[test]
fn items_of_a_file_name_a_tuple_struct_s_fields_by_position() {
    // Arrange
    let text = "pub struct Pair(pub u32, u64);";

    // Act
    let items = items(text);

    // Assert
    let names: Vec<&str> = items.structs[0]
        .fields
        .iter()
        .map(|field| field.name.as_str())
        .collect();
    assert_eq!(names, vec!["0", "1"]);
}

#[test]
fn items_of_a_file_name_an_impl_on_a_reference_by_its_type_and_leave_out_other_types() {
    // Arrange
    let text =
        "impl Shown for &Hub { fn show(&self) {} }\nimpl Shown for (u8, u8) { fn show(&self) {} }";

    // Act
    let items = items(text);

    // Assert
    let types: Vec<&str> = items
        .impls
        .iter()
        .map(|entry| entry.self_type.as_str())
        .collect();
    assert_eq!(types, vec!["Hub"]);
}
