// Copyright 2026 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the MIT License
// SPDX-License-Identifier: MIT

use octopus4rust_cli::reading::index::workspace_index::WorkspaceIndex;
use octopus4rust_cli::reading::sources::parsed_source::ParsedSource;
use octopus4rust_cli::reading::walking::effects::callee::Callee;
use octopus4rust_cli::reading::walking::effects::hand_off_resolver::HandOffResolver;
use std::collections::BTreeMap;
use syn::parse_file;

const SOURCE: &str = r"
fn settle(parts: &mut Parts, count: u32) { parts.store.put(count); }
fn tally(_: u32, parts: &mut Parts) {}
impl Rules { fn apply(parts: &mut Parts) {} fn judge(&self, parts: &mut Parts) {} }
impl Engine { fn drive(&mut self, parts: &mut Parts) {} }
impl Hub { fn helper(&mut self, parts: &mut Parts) {} fn assemble(parts: &mut Parts) {} }
";

fn index() -> WorkspaceIndex {
    WorkspaceIndex::new(&[ParsedSource {
        path: String::from("src/lib.rs"),
        member: 0,
        syntax: parse_file(SOURCE).expect("the case parses"),
    }])
}

fn names(names: &[&str]) -> Vec<String> {
    names.iter().map(|name| String::from(*name)).collect()
}

fn scope(bound: &[(&str, &[&str])]) -> BTreeMap<String, Vec<String>> {
    bound
        .iter()
        .map(|(name, chain)| (String::from(*name), names(chain)))
        .collect()
}

#[test]
fn own_of_a_body_s_function_called_by_path_binds_each_parameter_to_the_chain_given() {
    // Arrange
    let index = index();
    let given = vec![Some(names(&["parts"]))];

    // Act
    let resolved = HandOffResolver::new(&index, 0)
        .own("Hub", &Callee::Path(names(&["Self", "assemble"])), &given)
        .expect("the function is the body's");

    // Assert
    assert_eq!(resolved.name, "assemble");
    assert_eq!(resolved.scope, scope(&[("parts", &["parts"])]));
}

#[test]
fn own_of_a_body_s_method_binds_its_parameters_and_keeps_self() {
    // Arrange
    let index = index();
    let given = vec![Some(names(&["parts"]))];

    // Act
    let resolved = HandOffResolver::new(&index, 0)
        .own("Hub", &Callee::Method(String::from("helper")), &given)
        .expect("the method is the body's");

    // Assert
    assert_eq!(resolved.name, "helper");
    assert_eq!(
        resolved.scope,
        scope(&[("parts", &["parts"]), ("self", &[])])
    );
}

#[test]
fn own_of_a_name_the_body_lacks_is_none() {
    // Arrange
    let index = index();

    // Act
    let resolved =
        HandOffResolver::new(&index, 0).own("Hub", &Callee::Method(String::from("drive")), &[]);

    // Assert
    assert!(resolved.is_none());
}

#[test]
fn own_of_an_empty_path_is_none() {
    // Arrange
    let index = index();

    // Act
    let resolved = HandOffResolver::new(&index, 0).own("Hub", &Callee::Path(Vec::new()), &[]);

    // Assert
    assert!(resolved.is_none());
}

#[test]
fn resolve_of_a_free_function_binds_each_parameter_to_the_chain_given() {
    // Arrange
    let index = index();
    let given = vec![Some(names(&["parts"])), None];

    // Act
    let resolved = HandOffResolver::new(&index, 0)
        .resolve(&Callee::Path(names(&["settle"])), &given)
        .expect("the function is the crate's");

    // Assert
    assert_eq!(resolved.name, "settle");
    assert_eq!(resolved.scope, scope(&[("parts", &["parts"])]));
    assert_eq!(resolved.block.stmts.len(), 1);
}

#[test]
fn resolve_of_a_function_outside_the_crate_is_none() {
    // Arrange
    let index = index();
    let given = vec![Some(names(&["parts"]))];

    // Act
    let resolved = HandOffResolver::new(&index, 0)
        .resolve(&Callee::Path(names(&["elsewhere", "settle"])), &given);

    // Assert
    assert!(resolved.is_none());
}

#[test]
fn resolve_of_a_function_with_a_pattern_parameter_binds_only_its_named_ones() {
    // Arrange
    let index = index();
    let given = vec![Some(names(&["count"])), Some(names(&["parts"]))];

    // Act
    let resolved = HandOffResolver::new(&index, 0)
        .resolve(&Callee::Path(names(&["tally"])), &given)
        .expect("the function is the crate's");

    // Assert
    assert_eq!(resolved.scope, scope(&[("parts", &["parts"])]));
}

#[test]
fn resolve_of_a_method_binds_its_parameters_after_the_receiver() {
    // Arrange
    let index = index();
    let given = vec![Some(names(&["parts"]))];

    // Act
    let resolved = HandOffResolver::new(&index, 0)
        .resolve(&Callee::Method(String::from("drive")), &given)
        .expect("the method is the crate's");

    // Assert
    assert_eq!(resolved.name, "drive");
    assert_eq!(resolved.scope, scope(&[("parts", &["parts"])]));
}

#[test]
fn resolve_of_a_type_s_function_taking_self_binds_self_to_the_first_chain() {
    // Arrange
    let index = index();
    let given = vec![Some(names(&["rules"])), Some(names(&["parts"]))];

    // Act
    let resolved = HandOffResolver::new(&index, 0)
        .resolve(&Callee::Path(names(&["Rules", "judge"])), &given)
        .expect("the function is the crate's");

    // Assert
    assert_eq!(resolved.name, "Rules::judge");
    assert_eq!(
        resolved.scope,
        scope(&[("parts", &["parts"]), ("self", &["rules"])])
    );
}

#[test]
fn resolve_of_an_empty_path_is_none() {
    // Arrange
    let index = index();

    // Act
    let resolved = HandOffResolver::new(&index, 0).resolve(&Callee::Path(Vec::new()), &[]);

    // Assert
    assert!(resolved.is_none());
}
