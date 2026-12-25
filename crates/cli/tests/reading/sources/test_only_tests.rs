// Copyright 2026 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the MIT License
// SPDX-License-Identifier: MIT

use octopus4rust_cli::reading::sources::test_only::TestOnly;
use syn::ItemFn;
use syn::parse_str;

fn function(text: &str) -> ItemFn {
    parse_str(text).expect("the function parses")
}

#[test]
fn is_of_an_item_marked_for_tests_is_true() {
    // Arrange
    let item = function("#[cfg(test)]\nfn helper() {}");

    // Act & Assert
    assert!(TestOnly::new(&item.attrs).is());
}

#[test]
fn is_of_an_item_marked_otherwise_or_not_at_all_is_false() {
    // Arrange
    let items = [
        function("#[cfg(feature = \"std\")]\nfn helper() {}"),
        function("#[inline]\nfn helper() {}"),
        function("fn helper() {}"),
    ];

    // Act
    let marked: Vec<bool> = items
        .iter()
        .map(|item| TestOnly::new(&item.attrs).is())
        .collect();

    // Assert
    assert_eq!(marked, vec![false, false, false]);
}
