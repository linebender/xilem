// Copyright 2026 the Xilem Authors and the Druid Authors
// SPDX-License-Identifier: Apache-2.0

use tracing::info_span;
use understory_timing::TimerInstant;

use crate::app::RenderRoot;
use crate::core::{TimerData, TimerKey, Update, WidgetId};
use crate::passes::update::run_single_update_pass;
use crate::util::Duration;

pub(crate) fn duration_to_timer_ticks(duration: Duration) -> TimerInstant {
    u64::try_from(duration.as_nanos()).unwrap_or(u64::MAX)
}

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

    for (timer, id) in fired {
        match timer {
            TimerData::WidgetTimer(widget_id, timer_key) => {
                if root.global_state.timer_id(widget_id, timer_key) != Some(id) {
                    continue;
                }
                root.global_state.take_timer_id(widget_id, timer_key);
                fire_timer(root, widget_id, timer_key);
            }
            TimerData::TooltipHover(widget_id) => {
                let Some(pos) = root.global_state.last_mouse_pos else {
                    continue;
                };
                root.global_state.tooltip_timer_id = None;
                root.global_state.tooltip_already_fired = true;
                run_single_update_pass(root, Some(widget_id), |widget, ctx, props| {
                    widget.update(ctx, props, &Update::TooltipRequested(pos));
                });
            }
        }
    }
}
