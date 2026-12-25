// Copyright 2026 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the MIT License
// SPDX-License-Identifier: MIT

use octopus4rust_cli::reading::index::bound_names::BoundNames;
use syn::GenericParam;
use syn::Generics;
use syn::parse_str;

#[test]
fn names_of_bounds_are_their_traits_less_lifetimes_and_maybe_bounds() {
    // Arrange
    let generics: Generics =
        parse_str("<T: 'a + ?Sized + store::Store + Clock>").expect("the generics parse");
    let Some(GenericParam::Type(parameter)) = generics.params.first() else {
        panic!("the generics hold a type parameter");
    };

    // Act
    let names = BoundNames::new(&parameter.bounds).names();

    // Assert
    assert_eq!(names, vec![String::from("Store"), String::from("Clock")]);
}
