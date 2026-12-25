// Copyright 2026 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the MIT License
// SPDX-License-Identifier: MIT

use octopus4rust_cli::reading::callers::call_collector::CallCollector;
use octopus4rust_cli::reading::index::workspace_index::WorkspaceIndex;
use octopus4rust_cli::reading::sources::parsed_source::ParsedSource;
use std::collections::BTreeMap;
use std::collections::BTreeSet;
use syn::parse_file;

fn parsed(text: &str) -> ParsedSource {
    ParsedSource {
        path: String::from("src/lib.rs"),
        member: 0,
        syntax: parse_file(text).expect("the case parses"),
    }
}

fn set(names: &[&str]) -> BTreeSet<String> {
    names.iter().map(|name| String::from(*name)).collect()
}

#[test]
fn calls_of_an_index_leave_out_calls_on_expressions() {
    // Arrange
    let index = WorkspaceIndex::new(&[parsed("impl Hub { fn a(&self) { (self.make)(); } }")]);

    // Act
    let calls = CallCollector::default().calls(&index);

    // Assert
    assert!(calls.is_empty());
}

#[test]
fn calls_of_an_index_leave_out_test_modules() {
    // Arrange
    let index = WorkspaceIndex::new(&[parsed(
        "#[cfg(test)]\nmod tests { fn t(hub: &Hub) { hub.step(); } }",
    )]);

    // Act
    let calls = CallCollector::default().calls(&index);

    // Assert
    assert!(calls.is_empty());
}

#[test]
fn calls_of_an_index_name_each_call_with_the_types_whose_impls_make_it() {
    // Arrange
    let index = WorkspaceIndex::new(&[
        parsed(
            "impl Hub { fn a(&self) { self.step(); } }\nimpl Other { fn b(&self, hub: &Hub) { hub.step(); Hub::made(); } }",
        ),
        parsed("fn free(hub: &Hub) { println!(\"{}\", hub.shown()); }"),
    ]);

    // Act
    let calls = CallCollector::default().calls(&index);

    // Assert
    assert_eq!(
        calls,
        BTreeMap::from([
            (String::from("made"), set(&["Other"])),
            (String::from("shown"), set(&[""])),
            (String::from("step"), set(&["Hub", "Other"])),
        ])
    );
}
