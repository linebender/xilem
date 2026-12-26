// Copyright 2026 the Xilem Authors
// SPDX-License-Identifier: Apache-2.0

use alloc::vec::Vec;

use crate::{DynMessage, Environment, MessageCtx, ViewId, ViewPathTracker};

#[derive(Debug, Default)]
pub struct TestCtx(pub(crate) Vec<ViewId>, pub(crate) Environment);

impl ViewPathTracker for TestCtx {
    fn environment(&mut self) -> &mut Environment {
        &mut self.1
    }
    fn push_id(&mut self, id: ViewId) {
        self.0.push(id);
    }
    fn pop_id(&mut self) {
        self.0
            .pop()
            .expect("Each pop_id should have a matching push_id");
    }
    fn view_path(&mut self) -> &[ViewId] {
        &self.0
    }
}

impl TestCtx {
    pub fn path_is_empty(&self) -> bool {
        self.0.is_empty()
    }
    pub fn assert_empty(&self) {
        assert!(
            self.0.is_empty(),
            "Views should always match push_ids and pop_ids"
        );
    }
    pub fn with_message_context(
        &mut self,
        target_id_path: Vec<ViewId>,
        message: DynMessage,
        f: impl FnOnce(&mut MessageCtx),
    ) {
        let mut ctx = MessageCtx::new(core::mem::take(&mut self.1), target_id_path, message);
        f(&mut ctx);
        self.1 = ctx.finish().0;
    }
}
