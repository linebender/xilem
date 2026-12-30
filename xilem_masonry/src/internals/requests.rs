// Copyright 2026 the Xilem Authors
// SPDX-License-Identifier: Apache-2.0

use std::any::TypeId;
use std::collections::HashMap;
use std::collections::hash_map::Entry;
use std::fmt::Debug;
use std::hash::Hash;

use xilem_core::anymore::AnyDebug;

use crate::Symbol;
use crate::internals::GlobalQueue;
use crate::symbol::SymbolId;

#[derive(Debug, Default)]
pub(crate) struct Requests {
    // Values are always of type Hashmap<Req, RequestEntry>
    maps: HashMap<SymbolId, Box<dyn AnyDebug>>,
    types: HashMap<SymbolId, TypeInfo>,
}

#[derive(Debug)]
pub(crate) struct TypeInfo(TypeId, &'static str);

#[derive(Debug)]
pub(crate) struct RequestEntry {
    ref_count: usize,
}

impl Requests {
    pub(crate) fn new() -> Self {
        Self::default()
    }

    #[track_caller]
    pub(crate) fn register_request<Req: Debug + Clone + Eq + Hash + 'static>(
        &mut self,
        queue: &mut GlobalQueue,
        symbol: Symbol<Req>,
        request_key: Req,
    ) {
        self.register_type(symbol);
        let req_entry = self
            .map(symbol)
            .entry(request_key.clone())
            .or_insert(RequestEntry { ref_count: 0 });

        if req_entry.ref_count == 0 {
            queue.push_new_request(request_key);
        }
        req_entry.ref_count += 1;
    }

    #[track_caller]
    pub(crate) fn cancel_request<Req: Debug + Clone + Eq + Hash + 'static>(
        &mut self,
        queue: &mut GlobalQueue,
        symbol: Symbol<Req>,
        request_key: Req,
    ) {
        self.register_type(symbol);
        let req_entry = self
            .map(symbol)
            .entry(request_key.clone())
            .or_insert(RequestEntry { ref_count: 0 });

        if req_entry.ref_count == 0 {
            panic!("Canceling request for {request_key:?} which is already canceled");
        }
        if req_entry.ref_count == 1 {
            queue.push_request_canceled(request_key);
        }
        // TODO - Garbage-collect empty maps
        req_entry.ref_count -= 1;
    }

    #[track_caller]
    pub(crate) fn register_type<Req: Clone + 'static>(&mut self, symbol: Symbol<Req>) {
        match self.types.entry(symbol.id()) {
            Entry::Occupied(entry) => {
                let &TypeInfo(type_id, type_name) = entry.get();
                if type_id != TypeId::of::<Req>() {
                    let current = std::any::type_name::<Req>();
                    panic!(
                        "Request with {symbol} has inconsistent type: previous was {type_name}, current type is {current}"
                    );
                }
            }
            Entry::Vacant(entry) => {
                entry.insert(TypeInfo(TypeId::of::<Req>(), std::any::type_name::<Req>()));
            }
        }
    }

    pub(crate) fn map<Req: Debug + Clone + Eq + Hash + 'static>(
        &mut self,
        symbol: Symbol<Req>,
    ) -> &mut HashMap<Req, RequestEntry> {
        let any_map = self
            .maps
            .entry(symbol.id())
            .or_insert_with(|| Box::new(HashMap::<Req, RequestEntry>::new()));
        any_map
            .downcast_mut::<HashMap<Req, RequestEntry>>()
            .expect("Types should always match")
    }
}
