// Copyright 2026 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the MIT License
// SPDX-License-Identifier: MIT

use octopus4rust::model::access::Access;
use octopus4rust_cli::reading::index::workspace_index::WorkspaceIndex;
use octopus4rust_cli::reading::sources::parsed_source::ParsedSource;
use syn::parse_file;

fn index(text: &str) -> WorkspaceIndex {
    WorkspaceIndex::new(&[parsed(0, text)])
}

fn parsed(member: usize, text: &str) -> ParsedSource {
    ParsedSource {
        path: format!("m{member}/src/lib.rs"),
        member,
        syntax: parse_file(text).expect("the case parses"),
    }
}

#[test]
fn assoc_named_finds_a_function_of_the_type_s_impls() {
    // Arrange
    let index = index(
        "pub struct Hub;\nimpl Hub { fn settle(&mut self) {} }\nimpl Other { fn settle() {} }",
    );

    // Act
    let found = index.assoc_named("Hub", "settle", 0);

    // Assert
    assert_eq!(found.map(|function| function.sig.inputs.len()), Some(1));
}

#[test]
fn behaves_of_a_struct_implementing_a_workspace_trait_is_true() {
    // Arrange
    let index = index(
        "pub trait Shown { fn show(&self); }\npub struct Hub;\nimpl Shown for Hub { fn show(&self) {} }",
    );

    // Act & Assert
    assert!(index.behaves("Hub", 0));
}

#[test]
fn behaves_of_a_struct_implementing_only_outside_traits_is_false() {
    // Arrange
    let index = index(
        "pub struct Parts { pub count: u32 }\nimpl Default for Parts { fn default() -> Self { Self { count: 0 } } }",
    );

    // Act & Assert
    assert!(!index.behaves("Parts", 0));
}

#[test]
fn behaves_of_a_struct_with_an_inherent_method_is_true() {
    // Arrange
    let index = index("pub struct Hub;\nimpl Hub { fn step(&self) {} }");

    // Act & Assert
    assert!(index.behaves("Hub", 0));
}

#[test]
fn function_named_finds_a_free_function_of_the_member_only() {
    // Arrange
    let index = WorkspaceIndex::new(&[parsed(0, "fn settle() {}"), parsed(1, "fn other() {}")]);

    // Act
    let found = index
        .function_named("settle", 0)
        .map(|entry| entry.path.as_str());
    let elsewhere = index.function_named("other", 0);

    // Assert
    assert_eq!(found, Some("m0/src/lib.rs"));
    assert!(elsewhere.is_none());
}

#[test]
fn function_named_twice_in_the_member_finds_none() {
    // Arrange
    let index = index("mod one { fn settle() {} }\nmod two { fn settle() {} }");

    // Act
    let found = index.function_named("settle", 0);

    // Assert
    assert!(found.is_none());
}

#[test]
fn functions_list_every_free_function_read() {
    // Arrange
    let index = WorkspaceIndex::new(&[parsed(0, "fn a() {}"), parsed(1, "fn b() {}")]);

    // Act
    let names: Vec<&str> = index
        .functions()
        .iter()
        .map(|entry| entry.name.as_str())
        .collect();

    // Assert
    assert_eq!(names, vec!["a", "b"]);
}

#[test]
fn impls_list_every_impl_read() {
    // Arrange
    let index = WorkspaceIndex::new(&[parsed(0, "impl A {}"), parsed(1, "impl B {}")]);

    // Act
    let names: Vec<&str> = index
        .impls()
        .iter()
        .map(|entry| entry.self_type.as_str())
        .collect();

    // Assert
    assert_eq!(names, vec!["A", "B"]);
}

#[test]
fn impls_of_a_struct_give_its_impls_in_its_member_only() {
    // Arrange
    let index = WorkspaceIndex::new(&[
        parsed(
            0,
            "pub struct Hub;\nimpl Hub { fn a(&self) {} }\nimpl Other { fn b(&self) {} }",
        ),
        parsed(1, "impl Hub { fn c(&self) {} }"),
    ]);

    // Act
    let impls = index.impls_of("Hub", 0);

    // Assert
    let names: Vec<String> = impls
        .iter()
        .flat_map(|entry| {
            entry
                .methods
                .iter()
                .map(|method| method.sig.ident.to_string())
        })
        .collect();
    assert_eq!(names, vec![String::from("a")]);
}

#[test]
fn interior_of_a_plain_struct_and_trait_is_false() {
    // Arrange
    let index = index(
        "pub trait Store { fn get(&self) -> u32; }\npub struct Plain { value: u32 }\nimpl Store for Plain { fn get(&self) -> u32 { 0 } }",
    );

    // Act & Assert
    assert!(!index.interior("Store"));
    assert!(!index.interior("Plain"));
}

#[test]
fn interior_of_a_struct_holding_a_cell_is_true() {
    // Arrange
    let index = index("pub struct Counter { count: RefCell<u32> }");

    // Act & Assert
    assert!(index.interior("Counter"));
}

#[test]
fn interior_of_a_trait_implemented_by_a_struct_holding_a_lock_is_true() {
    // Arrange
    let index = index(
        "pub trait Store { fn get(&self) -> u32; }\npub struct Shared { value: Mutex<u32> }\nimpl Store for Shared { fn get(&self) -> u32 { 0 } }",
    );

    // Act & Assert
    assert!(index.interior("Store"));
}

#[test]
fn method_named_finds_a_method_only_when_one_impl_of_the_member_has_it() {
    // Arrange
    let index = index(
        "impl Hub { fn settle(&mut self) {} fn step(&self) {} }\nimpl Other { fn step(&self) {} }",
    );

    // Act
    let settle = index
        .method_named("settle", 0)
        .map(|method| method.sig.ident.to_string());
    let step = index.method_named("step", 0);

    // Assert
    assert_eq!(settle, Some(String::from("settle")));
    assert!(step.is_none());
}

#[test]
fn struct_named_prefers_the_member_s_own_and_falls_back_to_another() {
    // Arrange
    let index = WorkspaceIndex::new(&[
        parsed(0, "pub struct Hub { a: u32 }\npub struct Only;"),
        parsed(1, "pub struct Hub { a: u32, b: u32 }"),
    ]);

    // Act
    let own = index.struct_named("Hub", 1).map(|entry| entry.member);
    let fallback = index.struct_named("Only", 1).map(|entry| entry.member);

    // Assert
    assert_eq!(own, Some(1));
    assert_eq!(fallback, Some(0));
}

#[test]
fn structs_list_every_struct_read() {
    // Arrange
    let index = WorkspaceIndex::new(&[parsed(0, "pub struct A;"), parsed(1, "pub struct B;")]);

    // Act
    let names: Vec<&str> = index
        .structs()
        .iter()
        .map(|entry| entry.name.as_str())
        .collect();

    // Assert
    assert_eq!(names, vec!["A", "B"]);
}

#[test]
fn taken_of_a_trait_listed_written_or_read_is_that_access() {
    // Arrange
    let index = index("pub trait Clock { fn now(&self) -> u32; }")
        .with_taken(&[String::from("Clock")], &[String::from("Store")]);

    // Act
    let taken = [
        index.taken("Clock"),
        index.taken("Store"),
        index.taken("Other"),
    ];

    // Assert
    assert_eq!(taken, [Some(Access::Write), Some(Access::Read), None]);
}

#[test]
fn trait_named_finds_a_trait_of_any_member() {
    // Arrange
    let index = WorkspaceIndex::new(&[
        parsed(0, "pub struct A;"),
        parsed(1, "pub trait Store { fn get(&self); }"),
    ]);

    // Act
    let found = index.trait_named("Store").map(|entry| entry.member);

    // Assert
    assert_eq!(found, Some(1));
}

#[test]
fn trait_named_twice_finds_the_first_read() {
    // Arrange
    let index = WorkspaceIndex::new(&[
        parsed(0, "pub trait Store {}"),
        parsed(1, "pub trait Store { fn get(&self); }"),
    ]);

    // Act
    let found = index.trait_named("Store").map(|entry| entry.member);

    // Assert
    assert_eq!(found, Some(0));
}
