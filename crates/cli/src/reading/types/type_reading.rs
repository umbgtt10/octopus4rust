// Copyright 2026 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the MIT License
// SPDX-License-Identifier: MIT

use crate::reading::index::bound_names::BoundNames;
use crate::reading::index::workspace_index::WorkspaceIndex;
use crate::reading::types::contract_naming::ContractNaming;
use crate::reading::types::type_shape::TypeShape;
use std::collections::BTreeMap;
use syn::GenericArgument;
use syn::PathArguments;
use syn::Type;
use syn::TypePath;

const WRAPPERS: [&str; 13] = [
    "Arc", "Box", "Cell", "Mutex", "OnceCell", "Option", "Pin", "Rc", "RefCell", "RwLock", "Vec",
    "VecDeque", "Weak",
];

pub struct TypeReading<'a> {
    index: &'a WorkspaceIndex,
    bounds: &'a BTreeMap<String, Vec<String>>,
    member: usize,
}

impl<'a> TypeReading<'a> {
    pub fn new(
        index: &'a WorkspaceIndex,
        bounds: &'a BTreeMap<String, Vec<String>>,
        member: usize,
    ) -> Self {
        Self {
            index,
            bounds,
            member,
        }
    }

    pub fn shape(&self, ty: &Type) -> TypeShape {
        match ty {
            Type::Reference(reference) => self.shape(&reference.elem),
            Type::Paren(paren) => self.shape(&paren.elem),
            Type::TraitObject(object) => {
                ContractNaming::new(self.index).first(BoundNames::new(&object.bounds).names())
            }
            Type::ImplTrait(implemented) => {
                ContractNaming::new(self.index).first(BoundNames::new(&implemented.bounds).names())
            }
            Type::Path(path) => self.path_shape(path),
            _ => TypeShape::Data,
        }
    }

    fn path_shape(&self, typed: &TypePath) -> TypeShape {
        let Some(segment) = typed.path.segments.last().filter(|_| typed.qself.is_none()) else {
            return TypeShape::Data;
        };
        let name = segment.ident.to_string();
        if let Some(bounds) = self
            .bounds
            .get(&name)
            .filter(|_| typed.path.segments.len() == 1)
        {
            return ContractNaming::new(self.index).first(bounds.clone());
        }
        if WRAPPERS.contains(&name.as_str()) {
            return match &segment.arguments {
                PathArguments::AngleBracketed(arguments) => arguments
                    .args
                    .iter()
                    .find_map(|argument| match argument {
                        GenericArgument::Type(inner) => Some(self.shape(inner)),
                        _ => None,
                    })
                    .unwrap_or(TypeShape::Data),
                _ => TypeShape::Data,
            };
        }
        match self.index.struct_named(&name, self.member) {
            Some(_) => TypeShape::Struct(name),
            None => TypeShape::Data,
        }
    }
}
