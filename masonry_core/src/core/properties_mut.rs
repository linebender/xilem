// Copyright 2026 the Xilem Authors
// SPDX-License-Identifier: Apache-2.0

use crate::core::{ClassSet, Property, PropertyCache, PropertySet, PropertyStack};
use crate::util::AnyMap;

/// Mutable reference to a collection of [properties](Property) that a widget has access to.
///
/// Used by the [`Widget`](crate::core::Widget) trait during most passes.
#[derive(Debug)]
pub struct PropertiesMut<'a> {
    pub(crate) local: &'a mut PropertySet,
    pub(crate) default_map: &'a AnyMap,
    pub(crate) stack: &'a PropertyStack,
    pub(crate) class_set: &'a ClassSet,
}

// TODO - Better document local vs default properties.

impl PropertiesMut<'_> {
    /// Returns `true` if the widget has a local property of type `P`.
    ///
    /// Does not check default properties.
    pub fn contains<P: Property>(&self) -> bool {
        self.local.map.contains::<P>()
    }

    /// Returns ref to value of property `P`.
    ///
    /// Checks local properties first, then the property stack,
    /// then default properties, then [`Property::static_default()`].
    pub fn get<P: Property>(&self, cache: &mut PropertyCache) -> &P {
        // 1. Local properties
        if let Some(p) = self.local.map.get::<P>() {
            return p;
        }
        // 2. Property stack (writes to cache on miss)
        if let Some(p) = self.stack.resolve::<P>(cache, self.class_set) {
            return p;
        }
        // 3. Default properties
        if let Some(p) = self.default_map.get::<P>() {
            return p;
        }
        // 4. Static default
        P::static_default()
    }

    /// Returns copy of value of property `P`.
    ///
    /// Checks local properties first, then the property stack,
    /// then default properties, then [`Property::static_default()`].
    pub fn get_copy<P: Property + Copy>(&self, cache: &mut PropertyCache) -> P {
        *self.get(cache)
    }

    /// Sets local property `P` to given value. Returns the previous value if `P` was already set.
    ///
    /// Does not affect default properties.
    ///
    /// If you're using a `WidgetMut`, call [`WidgetMut::insert_prop`] instead.
    ///
    /// [`WidgetMut::insert_prop`]: crate::core::WidgetMut::insert_prop
    pub fn insert<P: Property>(&mut self, value: P) -> Option<P> {
        self.local.map.insert(value)
    }

    /// Removes local property `P`. Returns the previous value if `P` was set.
    ///
    /// Does not affect default properties.
    ///
    /// If you're using a `WidgetMut`, call [`WidgetMut::remove_prop`] instead.
    ///
    /// [`WidgetMut::remove_prop`]: crate::core::WidgetMut::remove_prop
    pub fn remove<P: Property>(&mut self) -> Option<P> {
        self.local.map.remove::<P>()
    }

    /// Returns a mutable reference to the local properties for direct access.
    pub fn local_properties(&mut self) -> &mut PropertySet {
        self.local
    }

    /// Returns a `PropertiesMut` for the same underlying data with a shorter lifetime.
    pub fn reborrow_mut(&mut self) -> PropertiesMut<'_> {
        PropertiesMut {
            local: &mut *self.local,
            default_map: self.default_map,
            stack: self.stack,
            class_set: self.class_set,
        }
    }
}
