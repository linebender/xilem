// Copyright 2025 the Xilem Authors
// SPDX-License-Identifier: Apache-2.0

//! Implementations of [`crate::ViewSequence`].

mod impl_array;
mod impl_option;
mod impl_tuples;
mod impl_vec;
mod without_elements;

pub use self::without_elements::*;
