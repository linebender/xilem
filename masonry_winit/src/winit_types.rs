// Copyright 2026 the Xilem Authors
// SPDX-License-Identifier: Apache-2.0

use masonry_core::core::ErasedAction;
use winit::window::WindowId as HandleId;

use crate::window::WindowId;

/// The type of the event loop used by Masonry.
///
/// This *will* be changed to allow custom event types, but is implemented this way for expedience
pub type EventLoop = winit::event_loop::EventLoop<MasonryUserEvent>;
/// The type of the event loop builder used by Masonry.
///
/// This *will* be changed to allow custom event types, but is implemented this way for expedience
pub type EventLoopBuilder = winit::event_loop::EventLoopBuilder<MasonryUserEvent>;

/// A proxy used to send events to the event loop
pub type EventLoopProxy = winit::event_loop::EventLoopProxy<MasonryUserEvent>;

/// The custom event type that we inject into winit's [`EventLoop`](winit::event_loop::EventLoop).
///
/// This represents the types that can be emitted during the event loop, but aren't emitted
/// by winit.
#[derive(Debug)]
pub enum MasonryUserEvent {
    /// An accessibility API emitted an event.
    ///
    /// This is how [`accesskit_winit`] routes its events to us.
    AccessKit(HandleId, accesskit_winit::WindowEvent),
    /// An action was emitted by something other than the widget tree.
    ///
    /// Higher-level GUI frameworks may send these to winit from background threads to wake up the event loop.
    AsyncAction(WindowId, ErasedAction),
}

impl From<accesskit_winit::Event> for MasonryUserEvent {
    fn from(event: accesskit_winit::Event) -> Self {
        Self::AccessKit(event.window_id, event.window_event)
    }
}
