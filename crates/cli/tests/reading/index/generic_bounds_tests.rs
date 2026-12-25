// Copyright 2026 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the MIT License
// SPDX-License-Identifier: MIT

use octopus4rust_cli::reading::index::generic_bounds::GenericBounds;
use std::collections::BTreeMap;
use syn::ItemStruct;
use syn::parse_str;

#[test]
fn bounds_of_generics_join_parameters_and_where_clauses_leaving_out_the_unbounded() {
    // Arrange
    let item: ItemStruct = parse_str(
        "struct Hub<'a, S: Store, C, D: 'a> where C: Clock, 'a: 'a, &'a D: Send + Probe, (S, C): Copy { s: S }",
    )
    .expect("the struct parses");

    // Act
    let bounds = GenericBounds::new(&item.generics).bounds();

    // Assert
    let expected: BTreeMap<String, Vec<String>> = BTreeMap::from([
        (String::from("C"), vec![String::from("Clock")]),
        (
            String::from("D"),
            vec![String::from("Send"), String::from("Probe")],
        ),
        (String::from("S"), vec![String::from("Store")]),
    ]);
    assert_eq!(bounds, expected);
}
