// Copyright 2026 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the MIT License
// SPDX-License-Identifier: MIT

use octopus4rust_cli::reading::walking::chains::pattern_binding::PatternBinding;
use syn::Stmt;
use syn::parse_str;

fn bindings(pattern: &str, chain: Option<&[&str]>) -> Vec<(String, Vec<String>)> {
    let statement: Stmt =
        parse_str(&format!("let {pattern} = value;")).expect("the binding parses");
    let Stmt::Local(local) = statement else {
        panic!("the statement is a binding");
    };
    PatternBinding::new(&local.pat).bindings(chain.map(names))
}

fn bound(name: &str, chain: &[&str]) -> (String, Vec<String>) {
    (String::from(name), names(chain))
}

fn names(names: &[&str]) -> Vec<String> {
    names.iter().map(|name| String::from(*name)).collect()
}

#[test]
fn bindings_of_a_name_bind_it_to_the_chain() {
    // Arrange & Act
    let bindings = bindings("parts", Some(&["parts"]));

    // Assert
    assert_eq!(bindings, vec![bound("parts", &["parts"])]);
}

#[test]
fn bindings_of_a_single_element_tuple_struct_bind_its_element() {
    // Arrange & Act
    let bindings = bindings("Some(parts)", Some(&["parts"]));

    // Assert
    assert_eq!(bindings, vec![bound("parts", &["parts"])]);
}

#[test]
fn bindings_of_a_struct_pattern_extend_the_chain_by_each_field() {
    // Arrange & Act
    let named = bindings("Parts { store, clock: ticking, .. }", Some(&["parts"]));
    let positional = bindings("Pair { 0: first }", Some(&["pair"]));

    // Assert
    assert_eq!(
        named,
        vec![
            bound("store", &["parts", "store"]),
            bound("ticking", &["parts", "clock"])
        ]
    );
    assert_eq!(positional, vec![bound("first", &["pair", "0"])]);
}

#[test]
fn bindings_of_a_typed_or_referenced_name_bind_the_name_inside() {
    // Arrange & Act
    let typed = bindings("parts: &mut Parts", Some(&["parts"]));
    let referenced = bindings("&log", Some(&["log"]));

    // Assert
    assert_eq!(typed, vec![bound("parts", &["parts"])]);
    assert_eq!(referenced, vec![bound("log", &["log"])]);
}

#[test]
fn bindings_of_another_pattern_are_none() {
    // Arrange & Act
    let bindings = bindings("_", Some(&["log"]));

    // Assert
    assert!(bindings.is_empty());
}

#[test]
fn bindings_without_a_chain_are_none() {
    // Arrange & Act
    let bindings = bindings("parts", None);

    // Assert
    assert!(bindings.is_empty());
}
