// Copyright 2026 the Xilem Authors and the Druid Authors
// SPDX-License-Identifier: Apache-2.0

use tracing::info_span;

use crate::app::RenderRoot;
use crate::core::{TimerKey, Update, WidgetId};
use crate::passes::update::run_single_update_pass;

pub(crate) fn fire_timer(root: &mut RenderRoot, target: WidgetId, key: TimerKey) {
    let _span = info_span!("update_timer").entered();

    run_single_update_pass(root, Some(target), |widget, ctx, props| {
        widget.update(ctx, props, &Update::TimerFired(key));
    });
}

/// See the [passes documentation](crate::doc::pass_system#timer-pass).
pub(crate) fn run_timers_pass(root: &mut RenderRoot) {
    if root.global_state.timers.is_empty() {
        return;
    }

    let now = root.global_state.timer_ticks();
    let mut fired = Vec::new();
    // Take a snapshot so setting a zero-delay timer cannot extend this batch.
    while let Some(timer) = root.global_state.timers.pop_expired(now) {
        let id = timer.id();
        fired.push((timer.into_target(), id));
    }

    for ((target, key), id) in fired {
        if root.global_state.timer_id(target, key) != Some(id) {
            continue;
        }
        root.global_state.take_timer_id(target, key);
        fire_timer(root, target, key);
    }
}
