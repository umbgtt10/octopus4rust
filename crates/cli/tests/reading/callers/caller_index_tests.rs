// Copyright 2026 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the MIT License
// SPDX-License-Identifier: MIT

use octopus4rust_cli::reading::callers::caller_index::CallerIndex;
use octopus4rust_cli::reading::index::workspace_index::WorkspaceIndex;
use octopus4rust_cli::reading::sources::parsed_source::ParsedSource;
use syn::parse_file;

const SOURCE: &str = r"
impl Hub { pub fn step(&self) {} pub fn entry(&self) { self.step(); } }
impl Other { fn drive(&self, hub: &Hub) { hub.entry(); } }
";

fn callers() -> CallerIndex {
    CallerIndex::new(&WorkspaceIndex::new(&[ParsedSource {
        path: String::from("src/lib.rs"),
        member: 0,
        syntax: parse_file(SOURCE).expect("the case parses"),
    }]))
}

#[test]
fn called_outside_of_a_method_another_type_calls_is_true() {
    // Arrange
    let callers = callers();

    // Act & Assert
    assert!(callers.called_outside("entry", "Hub"));
}

#[test]
fn called_outside_of_a_method_nobody_calls_is_false() {
    // Arrange
    let callers = callers();

    // Act & Assert
    assert!(!callers.called_outside("drive", "Other"));
}

#[test]
fn called_outside_of_a_method_only_its_own_type_calls_is_false() {
    // Arrange
    let callers = callers();

    // Act & Assert
    assert!(!callers.called_outside("step", "Hub"));
}
