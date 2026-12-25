// Copyright 2026 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the MIT License
// SPDX-License-Identifier: MIT

use octopus4rust::proposals::limit_check::LimitCheck;
use octopus4rust::proposals::placement_limits::PlacementLimits;

const LIMITS: PlacementLimits = PlacementLimits {
    files: 3,
    subfolders: 2,
};

fn files(files: &[&str]) -> Vec<String> {
    files.iter().map(|file| String::from(*file)).collect()
}

#[test]
fn within_of_files_their_folders_still_hold_is_true() {
    // Arrange
    let paths = files(&["src/a.rs", "src/one/b.rs"]);

    // Act
    let within = LimitCheck::new(&paths, LIMITS).within(&files(&["src/c.rs", "src/two/new/d.rs"]));

    // Assert
    assert!(within);
}

#[test]
fn within_past_the_files_a_folder_holds_is_false() {
    // Arrange
    let paths = files(&["src/a.rs", "src/b.rs"]);

    // Act
    let within = LimitCheck::new(&paths, LIMITS).within(&files(&["src/c.rs", "src/d.rs"]));

    // Assert
    assert!(!within);
}

#[test]
fn within_past_the_subfolders_a_folder_holds_is_false() {
    // Arrange
    let paths = files(&["src/a.rs", "src/one/b.rs"]);

    // Act
    let within =
        LimitCheck::new(&paths, LIMITS).within(&files(&["src/two/c.rs", "src/three/deep/d.rs"]));

    // Assert
    assert!(!within);
}
