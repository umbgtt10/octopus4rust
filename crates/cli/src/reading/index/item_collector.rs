// Copyright 2026 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the MIT License
// SPDX-License-Identifier: MIT

use crate::reading::index::bound_names::BoundNames;
use crate::reading::index::field_entry::FieldEntry;
use crate::reading::index::function_entry::FunctionEntry;
use crate::reading::index::generic_bounds::GenericBounds;
use crate::reading::index::impl_entry::ImplEntry;
use crate::reading::index::indexed_items::IndexedItems;
use crate::reading::index::path_name::PathName;
use crate::reading::index::receiver_reading::ReceiverReading;
use crate::reading::index::struct_entry::StructEntry;
use crate::reading::index::trait_entry::TraitEntry;
use crate::reading::index::type_name::TypeName;
use crate::reading::sources::test_only::TestOnly;
use syn::Fields;
use syn::File;
use syn::ImplItem;
use syn::ItemFn;
use syn::ItemImpl;
use syn::ItemMod;
use syn::ItemStruct;
use syn::ItemTrait;
use syn::TraitItem;
use syn::Visibility;
use syn::visit::Visit;
use syn::visit::visit_file;
use syn::visit::visit_item_mod;

pub struct ItemCollector {
    path: String,
    member: usize,
    items: IndexedItems,
}

impl ItemCollector {
    pub fn new(path: String, member: usize) -> Self {
        Self {
            path,
            member,
            items: IndexedItems::default(),
        }
    }

    pub fn items(self, file: &File) -> IndexedItems {
        let mut collector = self;
        visit_file(&mut collector, file);
        collector.items
    }
}

impl<'ast> Visit<'ast> for ItemCollector {
    fn visit_item_fn(&mut self, item: &'ast ItemFn) {
        if !TestOnly::new(&item.attrs).is() {
            self.items.functions.push(FunctionEntry {
                name: item.sig.ident.to_string(),
                member: self.member,
                path: self.path.clone(),
                item: item.clone(),
            });
        }
    }

    fn visit_item_impl(&mut self, item: &'ast ItemImpl) {
        let Some(self_type) = TypeName::new(&item.self_ty)
            .named()
            .filter(|_| !TestOnly::new(&item.attrs).is())
        else {
            return;
        };
        self.items.impls.push(ImplEntry {
            self_type,
            trait_name: item
                .trait_
                .as_ref()
                .map(|(path, _)| PathName::new(path).last()),
            member: self.member,
            path: self.path.clone(),
            methods: item
                .items
                .iter()
                .filter_map(|inner| match inner {
                    ImplItem::Fn(function) if !TestOnly::new(&function.attrs).is() => {
                        Some(function.clone())
                    }
                    _ => None,
                })
                .collect(),
        });
    }

    fn visit_item_mod(&mut self, item: &'ast ItemMod) {
        if !TestOnly::new(&item.attrs).is() {
            visit_item_mod(self, item);
        }
    }

    fn visit_item_struct(&mut self, item: &'ast ItemStruct) {
        if TestOnly::new(&item.attrs).is() {
            return;
        }
        let fields = match &item.fields {
            Fields::Named(named) => named.named.iter().collect(),
            Fields::Unnamed(unnamed) => unnamed.unnamed.iter().collect(),
            Fields::Unit => Vec::new(),
        };
        self.items.structs.push(StructEntry {
            name: item.ident.to_string(),
            path: self.path.clone(),
            member: self.member,
            line: item.ident.span().start().line,
            fields: fields
                .iter()
                .enumerate()
                .map(|(position, field)| FieldEntry {
                    name: field
                        .ident
                        .as_ref()
                        .map_or(position.to_string(), ToString::to_string),
                    public: matches!(field.vis, Visibility::Public(_)),
                    ty: field.ty.clone(),
                })
                .collect(),
            bounds: GenericBounds::new(&item.generics).bounds(),
        });
    }

    fn visit_item_trait(&mut self, item: &'ast ItemTrait) {
        if TestOnly::new(&item.attrs).is() {
            return;
        }
        self.items.traits.push(TraitEntry {
            name: item.ident.to_string(),
            member: self.member,
            methods: item
                .items
                .iter()
                .filter_map(|inner| match inner {
                    TraitItem::Fn(function) => Some((
                        function.sig.ident.to_string(),
                        ReceiverReading::new(&function.sig).receiver(),
                    )),
                    _ => None,
                })
                .collect(),
            supertraits: BoundNames::new(&item.supertraits).names(),
        });
    }
}
