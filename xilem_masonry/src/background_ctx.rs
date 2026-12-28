// Copyright 2026 the Xilem Authors
// SPDX-License-Identifier: Apache-2.0

pub struct BackgroundCtx<'a> {
    _todo: &'a (),
}

impl BackgroundCtx<'_> {
    pub fn new() -> Self {
        Self { _todo: &() }
    }
}

impl Default for BackgroundCtx<'_> {
    fn default() -> Self {
        Self::new()
    }
}
