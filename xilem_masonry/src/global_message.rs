// Copyright 2026 the Xilem Authors
// SPDX-License-Identifier: Apache-2.0

use xilem_core::DynMessage;

// FIXME: Rename this struct.
// We need a better naming scheme for events in Xilem and Masonry.

/// Message sent by widget views to the app root.
///
/// This is used in views and event handlers which want to have non-local effects
/// on the app state.
#[non_exhaustive]
#[derive(Debug)]
pub enum GlobalMessage {
    /// A new request for some data was [registered](crate::ViewCtx::register_request).
    ///
    /// This variant has a field representing the request "parameters".
    NewRequest(DynMessage),

    /// A given request is no longer present in the view tree.
    ///
    /// This variant has a field representing the request "parameters".
    RequestCanceled(DynMessage),
}
