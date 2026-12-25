// Copyright 2026 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the MIT License
// SPDX-License-Identifier: MIT

use octopus4rust_cli::reading::index::interior_types::InteriorTypes;
use syn::Type;
use syn::parse_str;

fn found(ty: &str) -> bool {
    let ty: Type = parse_str(ty).expect("the type parses");
    InteriorTypes::default().found(&ty)
}

#[test]
fn found_in_a_cell_a_lock_or_an_atomic_anywhere_in_the_type_is_true() {
    // Arrange & Act
    let found: Vec<bool> = [
        "RefCell<u32>",
        "Rc<Cell<u32>>",
        "Arc<Mutex<Vec<u8>>>",
        "std::sync::RwLock<u32>",
        "AtomicU64",
        "OnceCell<String>",
    ]
    .iter()
    .map(|ty| found(ty))
    .collect();

    // Assert
    assert_eq!(found, vec![true; 6]);
}

#[test]
fn found_in_plain_data_is_false() {
    // Arrange & Act
    let found: Vec<bool> = ["u32", "Vec<u8>", "Box<dyn Store>", "Option<Cellar>"]
        .iter()
        .map(|ty| found(ty))
        .collect();

    // Assert
    assert_eq!(found, vec![false; 4]);
}
