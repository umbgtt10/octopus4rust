// Copyright 2026 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the MIT License
// SPDX-License-Identifier: MIT

use octopus4rust::model::receiver::Receiver;
use syn::FnArg;
use syn::ReceiverKind;
use syn::Signature;
use syn::Type;

pub struct ReceiverReading<'a> {
    signature: &'a Signature,
}

impl<'a> ReceiverReading<'a> {
    pub fn new(signature: &'a Signature) -> Self {
        Self { signature }
    }

    pub fn receiver(&self) -> Receiver {
        match self.signature.inputs.first() {
            Some(FnArg::Receiver(receiver)) => match &receiver.kind {
                ReceiverKind::Reference(_, _, Some(_)) => Receiver::Mutable,
                ReceiverKind::Reference(_, _, None) => Receiver::Borrowed,
                ReceiverKind::Typed(_, ty) => Self::typed(ty),
                _ => Receiver::Owned,
            },
            _ => Receiver::Absent,
        }
    }

    fn typed(ty: &Type) -> Receiver {
        match ty {
            Type::Reference(reference) if reference.mutability.is_some() => Receiver::Mutable,
            Type::Reference(_) => Receiver::Borrowed,
            _ => Receiver::Owned,
        }
    }
}
