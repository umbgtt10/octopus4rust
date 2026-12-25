// Copyright 2026 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the MIT License
// SPDX-License-Identifier: MIT

use octopus4rust::edits::write_order::WriteOrder;
use octopus4rust::model::access::Access;
use octopus4rust::model::arm_touch::ArmTouch;
use octopus4rust::model::method_path::MethodPath;

const R: Access = Access::Read;
const W: Access = Access::Write;

fn path(touches: &[(usize, Access)]) -> MethodPath {
    MethodPath {
        touches: touches
            .iter()
            .map(|(arm, access)| ArmTouch {
                arm: *arm,
                access: *access,
            })
            .collect(),
    }
}

#[test]
fn before_of_a_path_writing_the_first_arm_first_is_true() {
    // Arrange
    let stepped = path(&[(1, R), (0, W), (1, W)]);

    // Act
    let before = WriteOrder::new(&stepped).before(0, 1);

    // Assert
    assert!(before);
}

#[test]
fn before_of_a_path_writing_the_second_arm_first_or_not_both_is_false() {
    // Arrange
    let paths = [
        path(&[(1, W), (0, W)]),
        path(&[(0, W), (1, R)]),
        path(&[(1, W)]),
    ];

    // Act
    let before = paths.map(|path| WriteOrder::new(&path).before(0, 1));

    // Assert
    assert_eq!(before, [false, false, false]);
}
