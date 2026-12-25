// Copyright 2026 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the MIT License
// SPDX-License-Identifier: MIT

use octopus4rust_cli::check::report::method_list::MethodList;

fn names(names: &[&str]) -> Vec<String> {
    names.iter().map(|name| String::from(*name)).collect()
}

#[test]
fn text_of_methods_counts_them_and_names_three_at_most() {
    // Arrange
    let lists = [
        names(&[]),
        names(&["record"]),
        names(&["a", "b", "c"]),
        names(&["a", "b", "c", "d"]),
    ];

    // Act
    let texts = lists.map(|list| MethodList::new(&list).text());

    // Assert
    assert_eq!(
        texts,
        [
            String::from("no method"),
            String::from("1 method: record"),
            String::from("3 methods: a, b, c"),
            String::from("4 methods: a, b, c, ..."),
        ]
    );
}
