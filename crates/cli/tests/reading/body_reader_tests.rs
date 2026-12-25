// Copyright 2026 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the MIT License
// SPDX-License-Identifier: MIT

use octopus4rust::model::access::Access;
use octopus4rust::model::arm::Arm;
use octopus4rust::model::arm_touch::ArmTouch;
use octopus4rust::model::body::Body;
use octopus4rust::model::helper_call::HelperCall;
use octopus4rust::model::method::Method;
use octopus4rust::model::method_path::MethodPath;
use octopus4rust::model::receiver::Receiver;
use octopus4rust_cli::reading::body_reader::BodyReader;
use octopus4rust_cli::reading::callers::caller_index::CallerIndex;
use octopus4rust_cli::reading::index::workspace_index::WorkspaceIndex;
use octopus4rust_cli::reading::sources::parsed_source::ParsedSource;
use syn::parse_file;

const SOURCE: &str = r"pub trait Store { fn put(&mut self, value: u32); fn get(&self) -> u32; }
pub trait Shown { fn show(&self) -> u32; }
pub struct Plain { count: u32 }
pub struct Ledger { store: Box<dyn Store>, count: u32 }
impl Ledger {
    pub fn new(store: Box<dyn Store>) -> Self { Self { store, count: 0 } }
    pub fn record(&mut self, value: u32) { self.store.put(value); }
    fn total(&self) -> u32 { self.store.get() }
}
impl Shown for Ledger { fn show(&self) -> u32 { self.total() } }
pub struct LedgerBuilder { store: Option<Box<dyn Store>> }
impl LedgerBuilder { pub fn build(self) -> Ledger { Ledger::new(self.store.unwrap()) } }
fn drive(ledger: &mut Ledger) { ledger.record(1); }
pub struct Parts { pub store: Box<dyn Store> }
";

fn bodies() -> Vec<Body> {
    bodies_of(SOURCE)
}

fn bodies_of(text: &str) -> Vec<Body> {
    let sources = [ParsedSource {
        path: String::from("one/src/lib.rs"),
        member: 0,
        syntax: parse_file(text).expect("the case parses"),
    }];
    let index = WorkspaceIndex::new(&sources);
    let callers = CallerIndex::new(&index);
    BodyReader::new(&index, &callers).bodies()
}

fn method(name: &str, line: usize, public: bool, receiver: Receiver) -> Method {
    Method {
        name: String::from(name),
        line,
        public,
        receiver,
        paths: vec![MethodPath::default()],
        calls: Vec::new(),
        called_outside: false,
        unresolved: Vec::new(),
        helpers: Vec::new(),
    }
}

fn touching(method: Method, access: Access) -> Method {
    Method {
        paths: vec![MethodPath {
            touches: vec![ArmTouch { arm: 0, access }],
        }],
        ..method
    }
}

#[test]
fn bodies_of_a_crate_are_its_structs_holding_arms_less_its_records() {
    // Arrange & Act
    let names: Vec<String> = bodies().into_iter().map(|body| body.name).collect();

    // Assert
    assert_eq!(
        names,
        vec![String::from("Ledger"), String::from("LedgerBuilder")]
    );
}

#[test]
fn bodies_of_a_crate_do_not_mark_a_build_returning_no_named_type() {
    // Arrange & Act
    let pair = bodies_of("pub trait Store { fn get(&self) -> u32; }\npub struct Pair { store: Box<dyn Store> }\nimpl Pair { pub fn build(self) -> (Box<dyn Store>, u8) { (self.store, 0) } }").remove(0);

    // Assert
    assert!(!pair.builder);
}

#[test]
fn bodies_of_a_crate_give_each_its_place_arms_and_methods() {
    // Arrange & Act
    let ledger = bodies().remove(0);

    // Assert
    let record = Method {
        called_outside: true,
        ..touching(method("record", 7, true, Receiver::Mutable), Access::Write)
    };
    let show = Method {
        calls: vec![String::from("total")],
        ..touching(method("show", 10, true, Receiver::Borrowed), Access::Read)
    };
    assert_eq!(
        ledger,
        Body {
            name: String::from("Ledger"),
            file: String::from("one/src/lib.rs"),
            line: 4,
            arms: vec![Arm {
                name: String::from("store"),
                contract: String::from("Store"),
            }],
            methods: vec![
                Method {
                    called_outside: true,
                    ..method("new", 6, true, Receiver::Absent)
                },
                record,
                touching(method("total", 8, false, Receiver::Borrowed), Access::Read),
                show,
            ],
            builder: false,
        }
    );
}

#[test]
fn bodies_of_a_crate_mark_a_builder() {
    // Arrange & Act
    let builder = bodies().remove(1);

    // Assert
    assert!(builder.builder);
}

#[test]
fn bodies_of_a_crate_name_each_helper_a_method_hands_its_arms_to() {
    // Arrange
    let text = r"pub trait Store { fn put(&mut self, value: u32); }
pub trait Clock { fn tick(&mut self); }
pub struct Parts { pub store: Box<dyn Store>, pub clock: Box<dyn Clock> }
pub struct Hub { parts: Parts }
impl Hub { pub fn settle(&mut self) { apply(&mut self.parts); } }
fn apply(parts: &mut Parts) { parts.store.put(1); }
";

    // Act
    let bodies = bodies_of(text);

    // Assert
    let helpers: Vec<Vec<HelperCall>> = bodies
        .into_iter()
        .flat_map(|body| body.methods)
        .map(|method| method.helpers)
        .collect();
    assert_eq!(
        helpers,
        vec![vec![HelperCall {
            callee: String::from("apply"),
            given: vec![0, 1],
            touched: vec![0],
        }]]
    );
}
