// Copyright 2026 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the MIT License
// SPDX-License-Identifier: MIT

use octopus4rust::model::arm::Arm;
use octopus4rust_cli::reading::index::workspace_index::WorkspaceIndex;
use octopus4rust_cli::reading::sources::parsed_source::ParsedSource;
use octopus4rust_cli::reading::types::arm_finder::ArmFinder;
use syn::parse_file;

const SOURCE: &str = r"
pub trait Store { fn put(&mut self, value: u32); }
pub trait Clock { fn now(&self) -> u32; }
pub struct Parts { pub store: Box<dyn Store>, pub clock: Box<dyn Clock>, pub count: u32 }
pub struct Engine { store: Box<dyn Store> }
impl Engine { pub fn run(&mut self) {} }
pub struct Tally { count: u32 }
impl Tally { pub fn add(&mut self) {} }
pub struct Looped { pub next: Box<Looped>, pub store: Box<dyn Store> }
pub struct Hub<C: Clock> { parts: Parts, engine: Engine, tally: Tally, clock: C, looped: Looped }
";

fn arm(name: &str, contract: &str) -> Arm {
    Arm {
        name: String::from(name),
        contract: String::from(contract),
    }
}

fn arms_of(name: &str) -> Vec<Arm> {
    let index = WorkspaceIndex::new(&[ParsedSource {
        path: String::from("src/lib.rs"),
        member: 0,
        syntax: parse_file(SOURCE).expect("the case parses"),
    }]);
    let entry = index
        .struct_named(name, 0)
        .expect("the case holds the struct")
        .clone();
    ArmFinder::new(&index).arms(&entry)
}

#[test]
fn arms_of_a_body_count_through_records_name_objects_once_and_skip_state() {
    // Arrange & Act
    let arms = arms_of("Hub");

    // Assert
    assert_eq!(
        arms,
        vec![
            arm("parts.store", "Store"),
            arm("parts.clock", "Clock"),
            arm("engine", "Engine"),
            arm("clock", "Clock"),
            arm("looped.store", "Store"),
        ]
    );
}

#[test]
fn arms_of_a_record_are_its_trait_typed_fields() {
    // Arrange & Act
    let arms = arms_of("Parts");

    // Assert
    assert_eq!(arms, vec![arm("store", "Store"), arm("clock", "Clock")]);
}

#[test]
fn arms_of_a_record_holding_itself_stop_at_the_loop() {
    // Arrange & Act
    let arms = arms_of("Looped");

    // Assert
    assert_eq!(arms, vec![arm("store", "Store")]);
}
