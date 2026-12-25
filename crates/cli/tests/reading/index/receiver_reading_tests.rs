// Copyright 2026 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the MIT License
// SPDX-License-Identifier: MIT

use octopus4rust::model::receiver::Receiver;
use octopus4rust_cli::reading::index::receiver_reading::ReceiverReading;
use syn::ImplItemFn;
use syn::parse_str;

fn receiver_of(text: &str) -> Receiver {
    let function: ImplItemFn = parse_str(text).expect("the method parses");
    ReceiverReading::new(&function.sig).receiver()
}

#[test]
fn receiver_of_a_function_without_self_is_absent() {
    // Arrange & Act
    let receiver = receiver_of("fn new() -> u32 { 0 }");

    // Assert
    assert_eq!(receiver, Receiver::Absent);
}

#[test]
fn receiver_of_a_method_borrowing_self_is_borrowed() {
    // Arrange & Act
    let receiver = receiver_of("fn get(&self) -> u32 { 0 }");

    // Assert
    assert_eq!(receiver, Receiver::Borrowed);
}

#[test]
fn receiver_of_a_method_borrowing_self_mutably_is_mutable() {
    // Arrange & Act
    let receiver = receiver_of("fn put(&mut self, value: u32) {}");

    // Assert
    assert_eq!(receiver, Receiver::Mutable);
}

#[test]
fn receiver_of_a_method_taking_self_is_owned() {
    // Arrange & Act
    let receiver = receiver_of("fn build(self) -> u32 { 0 }");

    // Assert
    assert_eq!(receiver, Receiver::Owned);
}

#[test]
fn receiver_of_a_method_typing_self_as_a_borrow_is_borrowed() {
    // Arrange & Act
    let receiver = receiver_of("fn run(self: &Self) {}");

    // Assert
    assert_eq!(receiver, Receiver::Borrowed);
}

#[test]
fn receiver_of_a_method_typing_self_as_a_mutable_borrow_is_mutable() {
    // Arrange & Act
    let receiver = receiver_of("fn run(self: &mut Self) {}");

    // Assert
    assert_eq!(receiver, Receiver::Mutable);
}

#[test]
fn receiver_of_a_method_typing_self_otherwise_is_owned() {
    // Arrange & Act
    let receiver = receiver_of("fn run(self: Box<Self>) {}");

    // Assert
    assert_eq!(receiver, Receiver::Owned);
}
