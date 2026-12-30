// Copyright 2024 the Xilem Authors
// SPDX-License-Identifier: Apache-2.0

#![deny(unreachable_pub)]
#![expect(clippy::missing_assert_message, reason = "Deferred: Noisy")]

// TODO - Remove those.
#[cfg(test)]
mod one_of;
#[cfg(test)]
mod orphan;

mod harness;
mod seq_tracker;
mod test_ctx;
mod test_element;
mod test_views;

pub use harness::*;
pub use seq_tracker::*;
pub use test_ctx::*;
pub use test_element::*;
pub use test_views::*;

#[derive(PartialEq, Eq, Debug, Clone, Copy)]
pub enum Operation {
    Build(u32),
    // TODO - Replace with RebuildTo(u32)
    Rebuild { from: u32, to: u32 },
    Teardown(u32),
    Replace(u32),
}

#[non_exhaustive]
#[derive(Clone, Debug)]
pub struct TestAction {
    pub id: u32,
}

// TODO - Remove
#[track_caller]
pub fn assert_action(result: crate::MessageResult<TestAction>, id: u32) {
    let crate::MessageResult::Action(inner) = result else {
        panic!()
    };
    assert_eq!(inner.id, id);
}
