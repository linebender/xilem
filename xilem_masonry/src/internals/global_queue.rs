// Copyright 2026 the Xilem Authors
// SPDX-License-Identifier: Apache-2.0

use std::collections::VecDeque;

use xilem_core::DynMessage;
use xilem_core::anymore::AnyDebug;

use crate::GlobalMessage;

#[derive(Debug, Default)]
pub(crate) struct GlobalQueue {
    pub(crate) queue: VecDeque<GlobalMessage>,
}

impl GlobalQueue {
    pub(crate) fn new() -> Self {
        Self::default()
    }

    pub(crate) fn push_new_request<Req: AnyDebug>(&mut self, req: Req) {
        self.queue
            .push_back(GlobalMessage::NewRequest(DynMessage(Box::new(req))));
    }

    pub(crate) fn push_request_canceled<Req: AnyDebug>(&mut self, req: Req) {
        self.queue
            .push_back(GlobalMessage::RequestCanceled(DynMessage(Box::new(req))));
    }
}
