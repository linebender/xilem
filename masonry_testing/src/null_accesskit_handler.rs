// Copyright 2026 the Xilem Authors and the Druid Authors
// SPDX-License-Identifier: Apache-2.0

// TODO - Rename to NullAccessKitHandler
pub(crate) struct NoOpTreeChangeHandler;

impl accesskit_consumer::TreeChangeHandler for NoOpTreeChangeHandler {
    fn node_added(&mut self, _node: &accesskit_consumer::NodeRef<'_>) {}

    fn node_updated(
        &mut self,
        _old_node: &accesskit_consumer::NodeRef<'_>,
        _new_node: &accesskit_consumer::NodeRef<'_>,
    ) {
    }

    fn focus_moved(
        &mut self,
        _old_node: Option<&accesskit_consumer::NodeRef<'_>>,
        _new_node: Option<&accesskit_consumer::NodeRef<'_>>,
    ) {
    }

    fn node_removed(&mut self, _node: &accesskit_consumer::NodeRef<'_>) {}
}
