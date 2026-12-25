// Copyright 2026 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the MIT License
// SPDX-License-Identifier: MIT

use octopus4rust::proposals::folder_count::FolderCount;
use std::collections::BTreeSet;

fn paths() -> Vec<String> {
    [
        "lib.rs",
        "node/src/hub.rs",
        "node/src/lib.rs",
        "node/src/parts/clock.rs",
        "node/src/parts/deep/store.rs",
        "node/src/rules/rule.rs",
    ]
    .iter()
    .map(|path| String::from(*path))
    .collect()
}

#[test]
fn exists_of_a_folder_holding_files_or_folders_is_true_and_of_any_other_false() {
    // Arrange
    let paths = paths();
    let count = FolderCount::new(&paths);

    // Act
    let found = [
        "",
        "node",
        "node/src/parts",
        "node/src/reactions",
        "node/sr",
    ]
    .map(|folder| count.exists(folder));

    // Assert
    assert_eq!(found, [true, true, true, false, false]);
}

#[test]
fn files_of_a_folder_count_only_those_directly_in_it() {
    // Arrange
    let paths = paths();
    let count = FolderCount::new(&paths);

    // Act
    let files = [
        "",
        "node",
        "node/src",
        "node/src/parts",
        "node/src/reactions",
    ]
    .map(|folder| count.files(folder));

    // Assert
    assert_eq!(files, [1, 0, 2, 1, 0]);
}

#[test]
fn joined_of_a_folder_and_a_name_is_their_path_or_the_name_at_the_root() {
    // Arrange & Act
    let joined = [
        FolderCount::joined("node/src", "hub.rs"),
        FolderCount::joined("", "lib.rs"),
    ];

    // Assert
    assert_eq!(
        joined,
        [String::from("node/src/hub.rs"), String::from("lib.rs")]
    );
}

#[test]
fn parent_of_a_path_is_its_folder_or_the_root() {
    // Arrange & Act
    let parents = [
        FolderCount::parent("node/src/hub.rs"),
        FolderCount::parent("lib.rs"),
    ];

    // Assert
    assert_eq!(parents, ["node/src", ""]);
}

#[test]
fn subfolders_of_a_folder_name_only_its_direct_children() {
    // Arrange
    let paths = paths();

    // Act
    let subfolders = FolderCount::new(&paths).subfolders("node/src");

    // Assert
    assert_eq!(
        subfolders,
        BTreeSet::from([
            String::from("node/src/parts"),
            String::from("node/src/rules")
        ])
    );
}

#[test]
fn subfolders_of_the_root_name_its_top_folders() {
    // Arrange
    let paths = paths();

    // Act
    let subfolders = FolderCount::new(&paths).subfolders("");

    // Assert
    assert_eq!(subfolders, BTreeSet::from([String::from("node")]));
}
