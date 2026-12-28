// Copyright 2026 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the MIT License
// SPDX-License-Identifier: MIT

use octopus4rust_cli::reading::walking::chains::argument::Argument;
use octopus4rust_cli::reading::walking::chains::chain_resolver::ChainResolver;
use std::collections::BTreeMap;
use syn::Expr;
use syn::ExprCall;
use syn::parse_str;

fn chain(expr: &str) -> Option<Vec<String>> {
    let scope: BTreeMap<String, Vec<String>> = BTreeMap::from([
        (String::from("self"), Vec::new()),
        (String::from("parts"), vec![String::from("parts")]),
    ]);
    let expr: Expr = parse_str(expr).expect("the expression parses");
    ChainResolver::new(&scope).chain(&expr)
}

fn names(names: &[&str]) -> Option<Vec<String>> {
    Some(names.iter().map(|name| String::from(*name)).collect())
}

#[test]
fn arguments_of_a_call_give_each_its_chain_and_whether_it_is_lent_shared() {
    // Arrange
    let scope: BTreeMap<String, Vec<String>> = BTreeMap::from([
        (String::from("self"), Vec::new()),
        (String::from("parts"), vec![String::from("parts")]),
    ]);
    let call: ExprCall = parse_str("settle(&self.log, &mut parts, 1)").expect("the call parses");

    // Act
    let arguments = ChainResolver::new(&scope).arguments(&call.args);

    // Assert
    assert_eq!(
        arguments,
        vec![
            Argument {
                chain: names(&["log"]),
                shared: true
            },
            Argument {
                chain: names(&["parts"]),
                shared: false
            },
            Argument {
                chain: None,
                shared: false
            },
        ]
    );
}

#[test]
fn arguments_of_a_call_lent_through_as_ref_or_as_deref_are_shared() {
    // Arrange
    let scope: BTreeMap<String, Vec<String>> = BTreeMap::from([(String::from("self"), Vec::new())]);
    let call: ExprCall =
        parse_str("settle(self.log.as_ref(), self.parts.as_deref(), self.log.as_mut())")
            .expect("the call parses");

    // Act
    let arguments = ChainResolver::new(&scope).arguments(&call.args);

    // Assert
    assert_eq!(
        arguments,
        vec![
            Argument {
                chain: names(&["log"]),
                shared: true
            },
            Argument {
                chain: names(&["parts"]),
                shared: true
            },
            Argument {
                chain: names(&["log"]),
                shared: false
            },
        ]
    );
}

#[test]
fn chain_of_a_call_that_is_no_unwrapping_is_none() {
    // Arrange & Act
    let chain = chain("self.store.get()");

    // Assert
    assert_eq!(chain, None);
}

#[test]
fn chain_of_a_name_out_of_scope_is_none() {
    // Arrange & Act
    let chain = chain("other.store");

    // Assert
    assert_eq!(chain, None);
}

#[test]
fn chain_of_a_tried_expression_is_the_chain_inside() {
    // Arrange & Act
    let chain = chain("self.parts?");

    // Assert
    assert_eq!(chain, names(&["parts"]));
}

#[test]
fn chain_of_a_tuple_field_names_its_position() {
    // Arrange & Act
    let chain = chain("self.0");

    // Assert
    assert_eq!(chain, names(&["0"]));
}

#[test]
fn chain_of_an_alias_starts_where_the_alias_points() {
    // Arrange & Act
    let chain = chain("parts.clock");

    // Assert
    assert_eq!(chain, names(&["parts", "clock"]));
}

#[test]
fn chain_of_borrows_derefs_and_unwrapping_calls_sees_through_them() {
    // Arrange & Act
    let chain = chain("&mut (*self.store.as_mut().unwrap())");

    // Assert
    assert_eq!(chain, names(&["store"]));
}

#[test]
fn chain_of_fields_from_self_names_each_field() {
    // Arrange & Act
    let chain = chain("self.parts.store");

    // Assert
    assert_eq!(chain, names(&["parts", "store"]));
}
