// Copyright 2026 the Xilem Authors
// SPDX-License-Identifier: Apache-2.0

use xilem_core::DynMessage;

// FIXME: Rename this struct.
// We need a better naming scheme for events in Xilem and Masonry.
#[non_exhaustive]
#[derive(Debug)]
pub enum GlobalMessage {
    NewRequest(DynMessage),
    RequestCanceled(DynMessage),
}
