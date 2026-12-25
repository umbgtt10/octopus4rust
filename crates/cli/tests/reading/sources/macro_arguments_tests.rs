// Copyright 2026 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the MIT License
// SPDX-License-Identifier: MIT

use octopus4rust_cli::reading::sources::macro_arguments::MacroArguments;
use syn::Expr;
use syn::Macro;
use syn::parse_str;

fn expressions(text: &str) -> Vec<Expr> {
    let mac: Macro = parse_str(text).expect("the macro parses");
    MacroArguments::new(&mac).expressions()
}

#[test]
fn each_hands_over_every_argument_in_order() {
    // Arrange
    let mac: Macro = parse_str("assert_eq!(self.store.get(), 0)").expect("the macro parses");
    let mut calls = Vec::new();

    // Act
    MacroArguments::new(&mac).each(|argument| calls.push(matches!(argument, Expr::MethodCall(_))));

    // Assert
    assert_eq!(calls, vec![true, false]);
}

#[test]
fn expressions_of_a_macro_are_its_comma_separated_arguments() {
    // Arrange & Act
    let expressions = expressions("assert_eq!(self.store.get(), 0)");

    // Assert
    assert_eq!(expressions.len(), 2);
    assert!(matches!(expressions[0], Expr::MethodCall(_)));
}

#[test]
fn expressions_of_a_macro_whose_body_is_no_list_of_expressions_are_none() {
    // Arrange & Act
    let expressions = expressions("vec![0; 4]");

    // Assert
    assert!(expressions.is_empty());
}
