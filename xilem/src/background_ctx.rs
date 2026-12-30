// Copyright 2026 the Xilem Authors
// SPDX-License-Identifier: Apache-2.0

use crate::proxy::BackgroundProxy;

/// A context handle passed to the [`XilemAppParams::with_global_callback()`] callback.
///
/// [`XilemAppParams::with_global_callback()`]: crate::XilemAppParams::with_global_callback
pub struct BackgroundCtx<'a> {
    proxy: &'a BackgroundProxy,
}

impl<'a> BackgroundCtx<'a> {
    pub(crate) fn new(proxy: &'a BackgroundProxy) -> Self {
        Self { proxy }
    }

    /// Return a proxy that can be used to wake up the main loop.
    pub fn proxy(&self) -> BackgroundProxy {
        self.proxy.clone()
    }
}
