// Copyright 2026 the Xilem Authors
// SPDX-License-Identifier: Apache-2.0

use std::fmt::Debug;
use std::sync::Arc;

use masonry_winit::app::{WakeUpEvent, WindowId};
use tokio::sync::mpsc::UnboundedSender;
use winit::event_loop::EventLoopClosed;

use crate::core::{ProxyError, RawProxy, SendMessage, ViewId};
use crate::xilem_app::AsyncAction;

pub(crate) type ProxyFn = dyn Fn() -> Result<(), EventLoopClosed<WakeUpEvent>> + Send + Sync;

pub(crate) struct WindowProxy {
    pub(crate) id: WindowId,
    pub(crate) sender: UnboundedSender<AsyncAction>,
    pub(crate) waker: Arc<ProxyFn>,
}

impl RawProxy for WindowProxy {
    fn send_message(&self, path: Arc<[ViewId]>, message: SendMessage) -> Result<(), ProxyError> {
        let window_id = self.id;
        let Ok(()) = self.sender.send(AsyncAction(window_id, path, message)) else {
            return Err(ProxyError::DriverFinished);
        };
        let Ok(()) = (self.waker)() else {
            return Err(ProxyError::DriverFinished);
        };
        Ok(())
    }

    fn dyn_debug(&self) -> &dyn Debug {
        self
    }
}

impl Debug for WindowProxy {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("WindowProxy")
            .field("id", &self.id)
            .field("sender", &self.sender)
            .finish_non_exhaustive()
    }
}
