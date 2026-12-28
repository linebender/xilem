// Copyright 2025 the Xilem Authors
// SPDX-License-Identifier: Apache-2.0

use megalodon::entities::{Account, Status};
use megalodon::megalodon::GetAccountStatusesInputOptions;
use xilem::WidgetView;
use xilem::core::one_of::{OneOf, OneOf3};
use xilem::core::views::fork;
use xilem::masonry::core::ArcStr;
use xilem::masonry::layout::AsUnit;
use xilem::palette::css;
use xilem::style::{Padding, Style, TextAlign};
use xilem::tokio::sync::mpsc::{UnboundedReceiver, UnboundedSender};
use xilem::views::{
    MainAxisAlignment, flex_col, flex_row, prose, request, sized_box, spinner, virtual_scroll,
    worker_raw,
};

use super::base_status;
use crate::Mastodon;
use crate::actions::Navigation;
use crate::background::TIMELINE_CONT_R;

const BUFFER: usize = 3;

#[derive(Debug, Default, Clone, PartialEq, Eq, Hash)]
pub(crate) struct TimelineContinuationRequest {
    /// The "max id" to send with the request.
    pub(crate) max_id: Option<String>,
}

/// The state needed to load and display a single timeline (i.e. a sequence of unrelated posts)
pub(crate) struct Timeline {
    /// The currently loaded statuses in the timeline.
    pub(crate) statuses: Vec<Status>,
    /// Whether we're currently expecting a response.
    pub(crate) pending_id: bool,
    /// Whether we've reached the end of this timeline
    pub(crate) at_end: bool,
    // We can't cache here due to Avatars not being cache busting ready.
    // /// Cached views for each status, as their input won't change.
    // pub(crate) cached_statuses: HashMap<i64, Arc<AnyWidgetView<Timeline, Navigation>>>,
    // TODO: Generalise to e.g. the explore page.
    pub(crate) user_id: ArcStr,
}

impl Timeline {
    pub(crate) fn new_for_account(account: Account) -> Self {
        Self {
            statuses: Vec::default(),
            pending_id: false,
            user_id: account.id.into(),
            at_end: false,
        }
    }

    #[allow(unused, reason = "TODO")]
    pub(crate) fn view(&mut self, mastodon: Mastodon) -> impl WidgetView<Self, Navigation> + use<> {
        // We clone the relevant user id for use in `worker_raw`
        // (We plan for the function which makes the future to have access to the app state, but that hasn't happened yet)
        let user = self.user_id.clone();
        virtual_scroll(
            // Show the statuses which have been loaded
            // We currently never unload previous statuses (note that the widgets but not the remainder are)
            // +1 to allow room for the spinner.
            // Note that we also launch the very first initial request from the spinner
            self.statuses.len() + 1,
            |timeline: &mut Self, idx| {
                // If we're "close" to the last downloaded item.
                let request = if idx + BUFFER >= timeline.statuses.len()
                        // And don't already have a request in flight
                        && !timeline.pending_id
                        && !timeline.at_end
                {
                    // Kick off the next request
                    timeline.pending_id = true;
                    let request_key = TimelineContinuationRequest {
                        // The max id is the newest status which will be excluded; i.e. we request
                        // all the statuses from before the last loaded one
                        // (If we haven't loaded any yet, we just load the first n)
                        max_id: timeline.statuses.last().map(|it| it.id.clone()),
                    };
                    Some(request(TIMELINE_CONT_R, request_key))
                } else {
                    None
                };
                let row = if idx == timeline.statuses.len() {
                    if timeline.at_end {
                        OneOf3::A(prose("End of timeline.").text_alignment(TextAlign::Center))
                    } else {
                        OneOf::B(
                            flex_row(spinner().dims(50.px()))
                                .main_axis_alignment(MainAxisAlignment::Center),
                        )
                    }
                } else {
                    // We would like to cache the status, but this is currently not supported due to `Avatars`
                    // (and everything environment-system) not being properly rebuild aware.
                    // This is planned, but the infra isn't in place yet.
                    // match timeline.cached_statuses.entry(idx) {
                    //     hash_map::Entry::Occupied(occupied_entry) => occupied_entry.get().clone(),
                    //     hash_map::Entry::Vacant(vacant_entry) => vacant_entry
                    //         .insert(Arc::new(timeline_status(&timeline.statuses[local_idx])))
                    //         .clone(),
                    // }
                    OneOf::C(timeline_status(&timeline.statuses[idx]))
                };
                fork(row, request.unwrap())
            },
        )
    }
}

/// The component for a single status in a [`Timeline`].
///
/// These statuses are currently not currently rendered with a reply indicator, media, etc.
/// This is planned. Reblogged statuses are also not currently handled correctly.
///
/// They are rendered with a surrounding padded box.
// TODO: Work out how much of this component can be reused in a reply timeline.
// I think you want the same thing, but without the box, and without any "this is a reply" indicator.
// It also wouldn't need to handle reblogs (the API doesn't provide any way to make a reply status which is a reblog).
// N.b. API wise, there's no reason that you can't reply to a "reblog" status. TODO: Confirm this
pub(crate) fn timeline_status(status: &Status) -> impl WidgetView<Timeline, Navigation> + use<> {
    let (info_line, primary_status) = if let Some(reblog) = status.reblog.as_ref() {
        (
            Some(prose(format!("🔄 {} boosted", status.account.display_name))),
            &**reblog,
        )
    } else {
        (None, status)
    };
    // Use a wrapping sized box for margin
    sized_box(
        sized_box(flex_col((info_line, base_status(primary_status))))
            .border(css::WHITE, 2.px())
            .padding(10.px())
            .corner_radius(5.px()),
    )
    .padding(Padding::from_vh(5.px(), 4.px()))
}
