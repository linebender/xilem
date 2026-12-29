// Copyright 2025 the Xilem Authors
// SPDX-License-Identifier: Apache-2.0

use std::any::TypeId;
use std::collections::{HashMap, HashSet, VecDeque};
use std::fmt::Debug;
use std::hash::Hash;
use std::sync::Arc;

use masonry::core::{FromDynWidget, Property, Widget, WidgetId, WidgetMut};

use crate::core::{Environment, RawProxy, ViewId, ViewPathTracker};
use crate::internals::{GlobalQueue, Requests};
use crate::{GlobalMessage, Pod, Symbol};

/// A context type passed to various methods of Xilem traits.
pub struct ViewCtx {
    /// The map from a widgets id to its position in the View tree.
    ///
    /// This includes only the widgets which might send actions
    widget_map: HashMap<WidgetId, Vec<ViewId>>,
    id_path: Vec<ViewId>,
    proxy: Arc<dyn RawProxy>,
    runtime: Arc<tokio::runtime::Runtime>,
    props_changed: HashSet<(WidgetId, TypeId)>,
    transforms_changed: HashSet<WidgetId>,
    environment: Environment,
    requests: Requests,
    queue: GlobalQueue,
}

impl ViewPathTracker for ViewCtx {
    fn push_id(&mut self, id: ViewId) {
        self.id_path.push(id);
    }

    fn pop_id(&mut self) {
        self.id_path.pop();
    }

    fn view_path(&mut self) -> &[ViewId] {
        &self.id_path
    }

    fn environment(&mut self) -> &mut Environment {
        &mut self.environment
    }
}

impl ViewCtx {
    /// Returns the list of ids of [`WidgetView`](crate::WidgetView)s that must be traversed to get the widget with the given id.
    ///
    /// Only applies to widgets on which [`Self::record_action_source`] was called.
    pub fn get_id_path(&self, widget_id: WidgetId) -> Option<&Vec<ViewId>> {
        self.widget_map.get(&widget_id)
    }

    // TODO - Remove?
    /// Wrapper around [`Pod::new()`].
    pub fn create_pod<W: Widget + FromDynWidget>(&mut self, widget: W) -> Pod<W> {
        Pod::new(widget)
    }

    /// Helper method which passes through the returned `Pod` and passes its id to [`Self::record_action_source`].
    pub fn with_action_widget<W: Widget + FromDynWidget + ?Sized>(
        &mut self,
        f: impl FnOnce(&mut Self) -> Pod<W>,
    ) -> Pod<W> {
        let value = f(self);
        self.record_action_source(value.new_widget.id());
        value
    }

    /// Records that the actions from the widget `id` should be routed to this view.
    pub fn record_action_source(&mut self, id: WidgetId) {
        let path = self.id_path.clone();
        self.widget_map.insert(id, path);
    }

    /// Removes this widget's id path from the routing map.
    pub fn teardown_action_source<W: Widget + FromDynWidget + ?Sized>(
        &mut self,
        widget: WidgetMut<'_, W>,
    ) {
        self.widget_map.remove(&widget.ctx.widget_id());
    }

    /// Returns a reference to the app's tokio runtime.
    pub fn runtime(&self) -> &tokio::runtime::Runtime {
        &self.runtime
    }

    /// Marks this view as requesting the specified data.
    ///
    /// Views that call this method should call [`Self::cancel_request()`] in their
    /// `teardown()` method.
    #[track_caller]
    pub fn register_request<Req: Debug + Clone + Eq + Hash + 'static>(
        &mut self,
        symbol: Symbol<Req>,
        request_key: Req,
    ) {
        self.requests
            .register_request(&mut self.queue, symbol, request_key);
    }

    /// Marks that this view is now longer requesting the specified data.
    #[track_caller]
    pub fn cancel_request<Req: Debug + Clone + Eq + Hash + 'static>(
        &mut self,
        symbol: Symbol<Req>,
        request_key: Req,
    ) {
        self.requests
            .cancel_request(&mut self.queue, symbol, request_key);
    }

    /// Marks the property `P` of the widget with the given id as changed.
    ///
    /// This is used to avoid bugs when multiple `Prop` views are stacked on the same widget.
    ///
    /// This should be reset at the end of each rebuild.
    pub fn mark_prop_changed<P: Property>(&mut self, id: WidgetId) {
        self.props_changed.insert((id, TypeId::of::<P>()));
    }

    /// Marks the transform of the widget with the given id as changed.
    ///
    /// This is used to avoid bugs when multiple `Transformed` views are stacked on the same widget.
    ///
    /// This should be reset at the end of each rebuild.
    pub fn mark_transform_changed(&mut self, id: WidgetId) {
        self.transforms_changed.insert(id);
    }

    /// Checks if the property `P` of the widget with the given id has changed during this rebuild.
    ///
    /// This is used to avoid bugs when multiple `Prop` views are stacked on the same widget.
    pub fn prop_has_changed<P: Property>(&self, id: WidgetId) -> bool {
        self.props_changed.contains(&(id, TypeId::of::<P>()))
    }

    /// Checks if the transform of the widget with the given id has changed during this rebuild.
    ///
    /// This is used to avoid bugs when multiple `Transformed` views are stacked on the same widget.
    pub fn transform_has_changed(&self, id: WidgetId) -> bool {
        self.transforms_changed.contains(&id)
    }

    /// Resets the changed properties for all widgets.
    ///
    /// This should be called at the start of each rebuild.
    pub fn reset_changed_props(&mut self) {
        self.props_changed.clear();
    }

    /// Resets the changed transforms for all widgets.
    ///
    /// This should be called at the start of each rebuild.
    pub fn reset_changed_transforms(&mut self) {
        self.transforms_changed.clear();
    }

    /// Returns an event queue to which [`SendMessage`](crate::core::SendMessage)s can be submitted.
    pub fn proxy(&self) -> Arc<dyn RawProxy + 'static> {
        self.proxy.clone()
    }

    // TODO - Find better way to split ViewCtx methods between
    // "for users" and "for frameworks"
    // Move to `internals` module?

    /// Creates a new `ViewCtx` for rebuilding the widget tree.
    ///
    /// You almost never need to call this method unless you're building your own framework.
    pub fn new(proxy: Arc<dyn RawProxy>, runtime: Arc<tokio::runtime::Runtime>) -> Self {
        Self {
            widget_map: HashMap::default(),
            id_path: Vec::new(),
            proxy,
            runtime,
            props_changed: HashSet::default(),
            transforms_changed: HashSet::default(),
            environment: Environment::new(),
            requests: Requests::new(),
            queue: GlobalQueue::new(),
        }
    }

    /// Take all the global events sent to this context handler.
    ///
    /// You almost never need to call this method unless you're building your own framework.
    pub fn take_events(&mut self) -> VecDeque<GlobalMessage> {
        std::mem::take(&mut self.queue.queue)
    }
}
