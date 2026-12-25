// Copyright 2026 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the MIT License
// SPDX-License-Identifier: MIT

use octopus4rust_cli::reading::index::path_name::PathName;
use syn::Path;
use syn::parse_str;

#[test]
fn last_of_a_path_is_its_last_segment() {
    // Arrange
    let path: Path = parse_str("store::traits::Store").expect("the path parses");

    // Act
    let last = PathName::new(&path).last();

    // Assert
    assert_eq!(last, "Store");
}
