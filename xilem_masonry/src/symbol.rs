// Copyright 2026 the Xilem Authors
// SPDX-License-Identifier: Apache-2.0

use std::marker::PhantomData;

use xilem_core::{DynMessage, anymore::AnyDebug};

/// The identity of a [`Selector`].
///
/// [`Selector`]: struct.Selector.html
pub(crate) type SymbolId = &'static str;

/// TODO - Document
pub struct Symbol<T>(SymbolId, PhantomData<T>);

impl<T> Symbol<T> {
    /// Create a new `Symbol` with the given string.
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
