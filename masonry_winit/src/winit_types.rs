// Copyright 2026 the Xilem Authors
// SPDX-License-Identifier: Apache-2.0

use winit::window::WindowId as HandleId;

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

/// Unit struct representing an event where a wake up is requested by a proxy.
///
/// See [`MasonryUserEvent::WakeUp`].
#[derive(Debug)]
pub struct WakeUpEvent;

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
    /// Something other than the widget tree requested that the event loop wake up.
    ///
    /// Higher-level GUI frameworks may send these to winit from background threads to wake up the event loop.
    WakeUp(WakeUpEvent),
}

impl From<accesskit_winit::Event> for MasonryUserEvent {
    fn from(event: accesskit_winit::Event) -> Self {
        Self::AccessKit(event.window_id, event.window_event)
    }
}

impl From<WakeUpEvent> for MasonryUserEvent {
    fn from(event: WakeUpEvent) -> Self {
        Self::WakeUp(event)
    }
}
