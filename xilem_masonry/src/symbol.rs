// Copyright 2026 the Xilem Authors
// SPDX-License-Identifier: Apache-2.0

use std::marker::PhantomData;

use xilem_core::{DynMessage, anymore::AnyDebug};

/// The identity of a [`Selector`].
///
/// [`Selector`]: struct.Selector.html
pub(crate) type SymbolId = &'static str;

/// A stateless marker meant to represent a specific type.
///
/// Some APIs in Xilem (such as global requests) inherently require passing
/// strictly-typed messages into a global type-erased queue.
///
/// The user is in control of both ends of that process (e.g. they send messages to
/// [`crate::ViewCtx`] and read messages from a backend-dependent handler) but can
/// still end up with downcast errors if they're not careful.
///
/// By requiring that users pass `Symbol` values to Xilem APIs,
/// they can be hardened against some types of error,
/// or give better messages when these errors happen.
///
/// You should usually create instances of `Symbol` as global constants, e.g.:
///
/// ```
/// # use xilem_masonry::Symbol;
/// # struct MyStatusStruct;
/// const STATUS_UPDATE: Symbol<MyStatusStruct> = Symbol::new("status-update");
/// ```
pub struct Symbol<T>(SymbolId, PhantomData<T>);

impl<T> Symbol<T> {
    /// Create a new `Symbol` with the given string.
    ///
    /// Every symbol should be created with a unique string;
    /// creating two symbols with the same string and different types provoke panics
    /// in Xilem APIs.
    pub const fn new(s: &'static str) -> Self {
        Self(s, PhantomData)
    }

    /// Returns the `SymbolId` identifying this `Symbol`.
    pub(crate) const fn id(self) -> SymbolId {
        self.0
    }

    /// Helper function for downcasting a [`DynMessage`].
    ///
    /// If the message is of type `T`, takes its value and replaces it with `Default::default()`,
    /// and returns the value.
    /// Else returns `None`.
    pub fn try_take(self, message: &mut DynMessage) -> Option<T>
    where
        T: Default + AnyDebug,
    {
        Some(std::mem::take(message.0.downcast_mut()?))
    }
}

impl<T> std::fmt::Debug for Symbol<T> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_tuple("Symbol")
            .field(&self.0)
            .field(&std::any::type_name::<T>())
            .finish()
    }
}

impl<T> std::fmt::Display for Symbol<T> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "Symbol({})", self.0)
    }
}

impl<T> Copy for Symbol<T> {}
impl<T> Clone for Symbol<T> {
    fn clone(&self) -> Self {
        *self
    }
}

impl<T> PartialEq for Symbol<T> {
    fn eq(&self, other: &Self) -> bool {
        self.0 == other.0
    }
}
impl<T> Eq for Symbol<T> {}
