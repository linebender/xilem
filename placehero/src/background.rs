// Copyright 2025 the Xilem Authors
// SPDX-License-Identifier: Apache-2.0

use std::collections::VecDeque;
use std::sync::Arc;

use megalodon::Megalodon;
use megalodon::entities::Status;
use megalodon::megalodon::GetAccountStatusesInputOptions;
use megalodon::response::Response;
use xilem::tokio::runtime::Runtime;
use xilem::tokio::sync::mpsc::{UnboundedReceiver, UnboundedSender};
use xilem::{BackgroundCtx, BackgroundProxy, GlobalMessage, Symbol};

use crate::components::TimelineContinuationRequest;
use crate::{MainState, Placehero};

type TimelineStatuses = Result<Response<Vec<Status>>, megalodon::error::Error>;

pub(crate) struct BackgroundDriver {
    runtime: Arc<Runtime>,
    snd_timeline_statuses: UnboundedSender<TimelineStatuses>,
    rcv_timeline_statuses: UnboundedReceiver<TimelineStatuses>,
}

pub(crate) const TIMELINE_CONT_R: Symbol<TimelineContinuationRequest> =
    Symbol::new("timeline-cont-request");

impl BackgroundDriver {
    pub(crate) fn new(runtime: Arc<Runtime>) -> Self {
        let (snd_timeline_statuses, rcv_timeline_statuses) =
            xilem::tokio::sync::mpsc::unbounded_channel();
        Self {
            runtime,
            snd_timeline_statuses,
            rcv_timeline_statuses,
        }
    }

    pub(crate) fn process_messages(
        &mut self,
        ctx: &mut BackgroundCtx<'_>,
        queue: VecDeque<GlobalMessage>,
        state: &mut MainState,
    ) {
        let MainState::Old(state) = state else {
            return;
        };

        for message in queue {
            match message {
                GlobalMessage::NewRequest(mut req) => {
                    if let Some(req) = TIMELINE_CONT_R.try_take(&mut req) {
                        self.timeline_cont_request(ctx.proxy().clone(), state, req);
                    }
                }
                GlobalMessage::RequestCanceled(_) => (),
                _ => (),
            }
        }

        println!("Hi!");
        debug_assert!(!self.rcv_timeline_statuses.is_closed(), "Unreachable");
        while let Ok(statuses) = self.rcv_timeline_statuses.try_recv() {
            println!("Hoooooooooo!");
            self.timeline_statuses_loaded(state, statuses);
        }
    }

    pub(crate) fn timeline_cont_request(
        &mut self,
        proxy: BackgroundProxy,
        state: &Placehero,
        req: TimelineContinuationRequest,
    ) {
        let mastodon = state.mastodon.clone();
        let snd_timeline_statuses = self.snd_timeline_statuses.clone();
        self.runtime.spawn(async move {
            let result = mastodon
                .get_account_statuses(
                    req.user_id,
                    Some(&GetAccountStatusesInputOptions {
                        max_id: req.max_id,
                        exclude_reblogs: Some(false),
                        exclude_replies: Some(true),
                        ..Default::default()
                    }),
                )
                .await;
            snd_timeline_statuses.send(dbg!(result)).unwrap();
            let _ = proxy.wake();
        });
    }

    pub(crate) fn timeline_statuses_loaded(
        &mut self,
        state: &mut Placehero,
        statuses: TimelineStatuses,
    ) {
        let Some(timeline) = &mut state.timeline else {
            return;
        };
        let Ok(mut response) = statuses else {
            todo!();
        };
        // If we get an empty response, that means we're at the end of
        // the timeline (...probably, this is undocumented)
        if dbg!(&response).json.is_empty() {
            timeline.at_end = true;
        }
        timeline.pending_id = false;
        timeline.statuses.append(&mut response.json);
    }
}
