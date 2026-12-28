// Copyright 2026 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the MIT License
// SPDX-License-Identifier: MIT

use octopus4rust::model::access::Access;
use octopus4rust_cli::reading::index::workspace_index::WorkspaceIndex;
use octopus4rust_cli::reading::sources::parsed_source::ParsedSource;
use octopus4rust_cli::reading::types::access_reading::AccessReading;
use syn::parse_file;

const SOURCE: &str = r"
pub trait Reader { fn peek(&self) -> u32; }
pub trait Store: Reader { fn put(&mut self, value: u32); fn get(&self) -> u32; fn take(self) -> u32; }
pub trait Listed: Iterator { fn first(&self) -> u32; }
pub trait Shared { fn get(&self) -> u32; }
pub trait Forth: Back { fn go(&self); }
pub trait Back: Forth { fn come(&self); }
pub struct Cached { value: RefCell<u32> }
impl Shared for Cached { fn get(&self) -> u32 { 0 } }
pub struct Engine { store: Box<dyn Store> }
impl Engine { pub fn run(&mut self) {} pub fn seen(&self) -> u32 { 0 } }
";

fn access(contract: &str, method: &str) -> Access {
    AccessReading::new(&index(), 0).access(contract, method)
}

fn index() -> WorkspaceIndex {
    WorkspaceIndex::new(&[ParsedSource {
        path: String::from("src/lib.rs"),
        member: 0,
        syntax: parse_file(SOURCE).expect("the case parses"),
    }])
}

#[test]
fn access_of_a_method_borrowing_self_mutably_or_taking_it_writes() {
    // Arrange & Act
    let accesses = [access("Store", "put"), access("Store", "take")];

    // Assert
    assert_eq!(accesses, [Access::Write, Access::Write]);
}

#[test]
fn access_of_a_method_borrowing_self_reads() {
    // Arrange & Act
    let access = access("Store", "get");

    // Assert
    assert_eq!(access, Access::Read);
}

#[test]
fn access_of_a_method_no_workspace_trait_declares_reads_unless_an_outside_supertrait_may() {
    // Arrange & Act
    let accesses = [access("Store", "unknown"), access("Listed", "next")];

    // Assert
    assert_eq!(accesses, [Access::Read, Access::Write]);
}

#[test]
fn access_of_a_method_traits_naming_each_other_do_not_declare_reads() {
    // Arrange & Act
    let access = access("Forth", "unknown");

    // Assert
    assert_eq!(access, Access::Read);
}

#[test]
fn access_of_a_supertrait_s_method_follows_its_receiver() {
    // Arrange & Act
    let access = access("Store", "peek");

    // Assert
    assert_eq!(access, Access::Read);
}

#[test]
fn access_of_a_trait_taken_as_written_or_read_is_that_access_whatever_its_receivers() {
    // Arrange
    let index = index().with_taken(
        &[String::from("Reader")],
        &[String::from("Store"), String::from("Clock")],
    );
    let reading = AccessReading::new(&index, 0);

    // Act
    let accesses = [
        reading.access("Reader", "peek"),
        reading.access("Store", "put"),
        reading.access("Clock", "tick"),
    ];

    // Assert
    assert_eq!(accesses, [Access::Write, Access::Read, Access::Read]);
}

#[test]
fn access_of_a_trait_with_an_interior_mutable_implementation_writes() {
    // Arrange & Act
    let access = access("Shared", "get");

    // Assert
    assert_eq!(access, Access::Write);
}

#[test]
fn access_of_an_object_s_methods_follows_their_receivers_and_writes_when_unknown() {
    // Arrange & Act
    let accesses = [
        access("Engine", "run"),
        access("Engine", "seen"),
        access("Engine", "unknown"),
    ];

    // Assert
    assert_eq!(accesses, [Access::Write, Access::Read, Access::Write]);
}

#[test]
fn access_of_an_outside_trait_writes() {
    // Arrange & Act
    let access = access("Fn", "call");

    // Assert
    assert_eq!(access, Access::Write);
}

#[test]
fn borrowed_of_a_trait_or_object_with_no_interior_mutability_reads() {
    // Arrange
    let index = index();
    let reading = AccessReading::new(&index, 0);

    // Act
    let accesses = [reading.borrowed("Store"), reading.borrowed("Engine")];

    // Assert
    assert_eq!(accesses, [Access::Read, Access::Read]);
}

#[test]
fn borrowed_of_a_trait_taken_as_written_or_read_is_that_access() {
    // Arrange
    let index = index().with_taken(&[String::from("Store")], &[String::from("Fn")]);
    let reading = AccessReading::new(&index, 0);

    // Act
    let accesses = [reading.borrowed("Store"), reading.borrowed("Fn")];

    // Assert
    assert_eq!(accesses, [Access::Write, Access::Read]);
}

#[test]
fn borrowed_of_an_interior_mutable_trait_an_outside_supertrait_or_an_outside_type_writes() {
    // Arrange
    let index = index();
    let reading = AccessReading::new(&index, 0);

    // Act
    let accesses = [
        reading.borrowed("Shared"),
        reading.borrowed("Listed"),
        reading.borrowed("Fn"),
    ];

    // Assert
    assert_eq!(accesses, [Access::Write, Access::Write, Access::Write]);
}
