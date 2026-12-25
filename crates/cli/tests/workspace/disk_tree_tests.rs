// Copyright 2026 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the MIT License
// SPDX-License-Identifier: MIT

use octopus4rust_cli::failures::run_failure::RunFailure;
use octopus4rust_cli::workspace::disk_tree::DiskTree;
use octopus4rust_cli::workspace::source_tree::SourceTree;
use std::path::Path;
use std::path::PathBuf;

fn clean_body() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("..")
        .join("..")
        .join("fixture")
        .join("clean-body")
}

#[test]
fn files_of_a_crate_folder_list_every_rust_file_sorted_and_nothing_else() {
    // Arrange
    let tree = DiskTree;

    // Act
    let files = tree.files(&clean_body()).expect("the fixture is there");

    // Assert
    assert_eq!(files, vec![String::from("src/lib.rs")]);
}

#[test]
fn files_of_a_missing_folder_fail_naming_it() {
    // Arrange
    let tree = DiskTree;

    // Act
    let failure = tree.files(Path::new("/nowhere"));

    // Assert
    assert!(matches!(failure, Err(RunFailure::Unreadable { path, .. }) if path == "/nowhere"));
}

#[test]
fn read_of_a_file_gives_its_text() {
    // Arrange
    let tree = DiskTree;

    // Act
    let text = tree.read(&clean_body().join("src").join("lib.rs"));

    // Assert
    assert!(
        text.expect("the fixture is there")
            .contains("pub struct Ledger")
    );
}

#[test]
fn read_of_a_missing_file_fails_naming_it() {
    // Arrange
    let tree = DiskTree;

    // Act
    let failure = tree.read(Path::new("/nowhere.rs"));

    // Assert
    assert!(matches!(failure, Err(RunFailure::Unreadable { path, .. }) if path == "/nowhere.rs"));
}
