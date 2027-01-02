// Copyright 2026 the Xilem Authors
// SPDX-License-Identifier: Apache-2.0

use std::sync::Arc;

use xilem_core::{ProxyError, RawProxy, SendMessage, ViewId};

#[derive(Debug)]
pub(crate) struct MockProxy;

impl RawProxy for MockProxy {
    fn send_message(&self, _path: Arc<[ViewId]>, _message: SendMessage) -> Result<(), ProxyError> {
        // FIXME
        Ok(())
    }

    fn dyn_debug(&self) -> &dyn std::fmt::Debug {
        self
    }
}
