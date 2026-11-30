# Masonry pass system

<!-- Copyright 2024 the Xilem Authors -->
<!-- SPDX-License-Identifier: Apache-2.0 -->

<div class="rustdoc-hidden">

> 💡 Tip
>
> This file is intended to be read in rustdoc.
> Use `cargo doc --open --package masonry --no-deps` and open the `doc` module.

</div>

Masonry's internal architecture is based on a set of **passes**, which are computations run over a subset of the widget tree during every frame.

Passes can be split into roughly three categories:

- **Event passes** are triggered by user interaction.
- **Rewrite passes** run after every event pass, may run multiple times until all invalidation flags are cleared.
- **Render passes** run just before rendering a new frame.

Note that unless otherwise specified, all passes run over widgets in depth-first preorder, where child order is determined by their position in the `children_ids()` array.


## Event passes

When a user interacts with the application in some way, like a mouse click, Masonry runs an **event pass** over the tree.
There are three types of event passes:

- **on_pointer_event:** covers positional events from the mouse and other pointing devices (pen, stylus, touchpad, etc).
- **on_text_event:** text input events like keyboard presses, IME, clipboard paste, etc.
- **on_access_event:** events from the OS's accessibility API.

When an event occurs, the application selects the widget targeted by the event.
For pointer events, this is either the widget under the pointer or the widget with pointer capture.
For text and accessibility events, this is the widget with focus.

The widget's event handling method (`on_pointer_event`, `on_text_event`, or `on_access_event`) is called.
Then, the same method is called for each of the widget's parents, up to the root.
This behavior is known in browsers as event bubbling.

### Animation pass

The **update_anim** pass runs an animation frame, which occurs at set intervals if the widget tree includes animated widgets.

It runs in depth-first preorder on all animated widgets in the tree.

The animation pass may be considered as a special event pass: it's not triggered by user interaction, and it doesn't bubble, but it's also triggered externally and sets off the rewrite passes.

### Timer delivery

Widget timers are delayed callbacks set with context methods such as [`UpdateCtx::set_timer`].
When a timer expires, Masonry delivers [`Update::TimerExpired`] with its key to the widget that set it.
A widget can cancel or replace a keyed timer until delivery begins, even if it is already due.
Removing a widget cancels its timers.

Timer delivery does not bubble to ancestors.
Like the animation pass, it is triggered externally by the host event loop and sets off the rewrite passes after delivery.
Timers are best for delayed one-shot UI behavior such as cursor blinking, tooltip delays, debounce, and long press recognition.
Use animation frames instead for visual state that should advance with frame cadence.

Custom backends can use [`RenderRoot::next_timer_deadline`](crate::app::RenderRoot::next_timer_deadline)
to schedule a wakeup and call [`RenderRoot::handle_timers`](crate::app::RenderRoot::handle_timers)
when the event loop wakes. Both use the root's monotonic clock.
Hosts that simulate time can supply a clock with [`RenderRoot::new_with_clock`](crate::app::RenderRoot::new_with_clock).
Tests can advance timers and animation frames together with `TestHarness::advance_time`.


## Rewrite passes

After an event pass, some flags may have been changed, and some values may have been invalidated and need to be recomputed.
To address these invalidations, Masonry runs a set of **rewrite passes** over the tree, in the following order:

- **mutate:** Runs callbacks with mutable access to the tree.
- **update_widget_tree:** Updates the tree when widgets are added or removed.
- **update_disabled:** Updates the disabled status of widgets.
- **update_stashed:** Updates the stashed status of widgets.
- **update_focusable:** Updates whether widgets have focusable children. (Internal-only, doesn't call widget methods.)
- **update_focus:** Updates the focused status of widgets.
- **layout:** Computes the layout of the widget tree, including layout-time pixel snapping.
- **update_scrolls:** Updates the scroll positions of widgets.
- **compose:** Assigns transforms to widgets.
- **update_pointer:** Updates the hovered status of widgets and the current cursor icon.
- **update_props:** Apply changes to computed properties when classes change.

The layout pass may call [`Widget::measure`] any number of times, including zero.
It may then call [`Widget::layout`].
The compose pass will call [`Widget::compose`] on widgets that requested compose.
Running [`Widget::layout`] also requests [`Widget::compose`] for that widget.
The update_xxx passes call the widgets' update method.

By default, each of these passes completes without doing any work, unless pass-dependent invalidation flags are set.
Each pass can generally request work for later passes; for instance, the mutate pass can invalidate the layout of a widget, in which case the layout pass will run on that widget and its children and parents.

Passes may also request work for *previous* passes, in which case all rewrite passes are run again in sequence.
For instance, the update_pointer pass may change a widget's size, requiring another layout pass.

To avoid infinite loops in those cases, the number of reruns has a static limit.
If passes are still requested past that limit, they're delayed to a later frame.

### The mutate pass

The **mutate** pass runs a list of callbacks with mutable access to the widget tree.
These callbacks can be queued with the `mutate_later()` method of various context types.

"Mutable access" means that those callbacks are given a [`WidgetMut`] to the widget that requested them, something that is otherwise only accessible from the owner of the global [`RenderRoot`] object.

If a callback is scheduled to run on a widget which is deleted before the callback is run, that callback is silently dropped.

*Note:* The mutate pass is meant to be *an escape hatch*.
It covers widgets which don't quite fit into the pass system and future use-cases that we didn't foresee while developing Masonry.
It's more powerful and gives complete access to the tree, but is also slightly more expensive and less idiomatic than doing things in other passes.

Widgets should try to fit their logic into the other passes, and use `mutate_later()` sparsely.

### The action pass

The **action** pass propagates a widget's action up the tree towards the app driver.
This allows any ancestor widget to react to descendant widget actions or to even set them as handled, stopping the propagation.
For example some complex widget might be a composition of more basic widgets and it might translate `Button` widget actions into its own actions.

### Update passes

Update passes mostly run internal calculations.
They compute if some widget's property has changed, and send it a matching `update` event (see "Status" section below).

For instance, if a user presses `Tab` and text focus moves to the next widget, Masonry will run the `update_focus` pass, which will automatically changed the "focused" status of the previously-focused widget and the newly-focused widget, and call their `update()` methods with relevant events.

#### "Update tree" pass

The `update_widget_tree` pass is a special case.
It is run when new widgets are added to the tree, or existing widgets are removed.

It will call the `register_children()` widget method on container widgets whose children changed, then the `update()` method with the [`WidgetAdded`] event on new widgets.

**Note:** Passes that send update events that concern a chain of parents like [`ChildFocusChanged`] or [`ChildHoveredChanged`] will send the event first to the innermost widget, then up the parent chain.

#### "Update disabled" pass

This pass is run when widgets are [disabled] or enabled.

It takes care of propagating disabled flags so that, if a widget is marked as disabled, all its children will be disabled as well.

#### "Update stashed" pass

This pass is run when widgets are [stashed] or un-stashed.

It's very similar to the "update disabled" pass, and takes care of propagating stashed flags.

#### "Update focusable" pass

This pass updates flags used to determine whether a widget has any descendant accepting focus.

It runs whenever a widget that accepts tab focus is added, removed, enabled, disabled, stashed or unstashed.
This makes sure that tab-browsing always lands on the right widget.

#### "Update focus" pass

This pass updates thing that need to change as a result of [text focus] having changed.

It updates focus-related flags and sends [`FocusChanged`] and [`ChildFocusChanged`] events.

It updates IME status and may send [`Ime::Disabled`] events to a widget and [`StartIme`] / [`EndIme`] signals to the platform.

#### "Update scroll" pass

This pass is requested when something happens that makes a widget want to be "scrolled into view", such as typing into a text input widget.

It iterates other the entire parent chain of this widget, and passes [`RequestPanToChild`] to each parent.

#### "Update pointer" pass

This pass updates thing that need to change as a result of either a pointer having moved, for things having moved/changed under a pointer.

It updates the hovered and [active] status of widgets and sends related events.

It also update the pointer's icon depending on which widget it's hovering.

#### "Update properties" pass

This pass is run whenever a widget's properties need to be re-computed.

Masonry's properties are computed, among other things, from a cascading stack of property sets with selectors that return whether a specific set of properties should be used based on classes and status flags.

When the widget's classes and status flags that were used to make that decision change, the cascading process should be run again.

The "update properties" pass runs through every widget that needs recomputation, evicts the properties whose value changed from the property cache, and calls `Widget::property_changed` with the relevant properties to request the relevant changes.


#### "Update fonts" pass

This pass informs widgets that the available set of fonts has changed.

If the widget uses fonts directly it'll have to invalidate its existing use and re-assess what fonts are available.


### Layout pass

The layout pass will determine the size of widgets, which might involve calling the `measure` methods on widgets.

Then as sizes get resolved, they get passed to the `layout` methods on widgets.

Unlike with other passes, container widgets' `Widget::layout()` method must "manually" recurse by calling [`LayoutCtx::layout_child`] for each of their children.
Not doing so is a logical bug, and may trigger debug assertions.
During layout, the parent chooses the origin and size for all its children.
When pixel snapping is active and the child's transform supports it, Masonry pixel-snaps the chosen border-box before the child's `Widget::layout()` method runs.
The resulting layout geometry is the local geometry used by paint, events, accessibility, and query contexts.

### Compose pass

The **compose** pass runs top-down and assigns transforms to children.
Transform-only presentation changes (e.g. scrolling) should request compose instead of requesting layout.
When snapping is active, compose quantizes scroll translation to integer device-pixel deltas so layout geometry remains snapped.

[`Widget::compose`] is called when the widget explicitly requests compose or after that widget's [`Widget::layout`] method runs.
It may also be called in other scenarios, but widgets should not rely on [`Widget::compose`] as a notification for every change to their window transform.

Compose is meant to be a cheaper way to position widgets than layout.
Because the compose pass is more limited than layout, it's easier to recompute in many situations.

For instance, if a widget in a list changes size, its siblings and parents must be re-laid out to account for the change; whereas changing a given widget's transform only affects its children.


## Render passes

Event and rewrite passes can invalidate how the widget tree is presented to the user.

If that happens, a redraw frame will be requested from the environment (e.g. the Winit event loop).
When the environment applies the redraw, it will run the **render passes** as needed:

- **paint:** The paint pass gets a Vello Scene description from each widget.
These scenes are then stitched together in pre-order: first the parent, then its first child, then *its* first child, etc.
- **accessibility:** The accessibility pass gets an AccessKit node description from each widget.
These nodes together form the accessibility tree.

Methods for these passes should be written under the assumption that they can be skipped or called multiple times for arbitrary reasons.
Therefore, their ability to affect the widget tree is limited.


## External mutation

Code with mutable access to the `RenderRoot`, like the Xilem app runner, can get mutable access to the root widget and all its children through the `edit_root_widget()` method, which takes a callback and passes it a `WidgetMut` to the root widget.

This is in effect a "mutate" pass which only processes one callback.

External mutation is how Xilem applies any changes to the widget tree produced by its reactive step.

`RenderRoot::edit_root_widget()` triggers the entire set of rewrite passes before returning.


## Pass context types

Some notes about pass context types:

- Render passes should be pure and can be skipped occasionally, therefore their context types ([`PaintCtx`] and [`AccessCtx`]) can't set invalidation flags or send signals.
- The `layout` and `compose` passes lay out all widgets, which are transiently invalid during the passes, therefore [`MeasureCtx`] and [`LayoutCtx`] cannot access the size and position of the `self` widget.
They can access the layout of children if they have already been laid out.
- For the same reason, [`MeasureCtx`], [`LayoutCtx`], and [`ComposeCtx`] cannot create a `WidgetRef` reference to a child.
- [`MutateCtx`], [`EventCtx`] and [`UpdateCtx`] can let you add and remove children.
- [`RegisterCtx`] can't do anything except register children.
- [`QueryCtx`] provides read-only information about the widget.

[`Widget`]: crate::core::Widget
[`Widget::measure`]: crate::core::Widget::measure
[`Widget::layout`]: crate::core::Widget::layout
[`Widget::compose`]: crate::core::Widget::compose
[`LayoutCtx::layout_child`]: crate::core::LayoutCtx::layout_child
[`WidgetMut`]: crate::core::WidgetMut
[`RenderRoot`]: crate::app::RenderRoot
[`PaintCtx`]: crate::core::PaintCtx
[`AccessCtx`]: crate::core::AccessCtx
[`MeasureCtx`]: crate::core::MeasureCtx
[`LayoutCtx`]: crate::core::LayoutCtx
[`ComposeCtx`]: crate::core::ComposeCtx
[`MutateCtx`]: crate::core::MutateCtx
[`EventCtx`]: crate::core::EventCtx
[`UpdateCtx`]: crate::core::UpdateCtx
[`RegisterCtx`]: crate::core::RegisterCtx
[`QueryCtx`]: crate::core::QueryCtx
[`WidgetAdded`]: crate::core::Update::WidgetAdded
[`Update::TimerExpired`]: crate::core::Update::TimerExpired
[`UpdateCtx::set_timer`]: crate::core::UpdateCtx::set_timer
[`Ime::Disabled`]: crate::core::Ime::Disabled
[`FocusChanged`]: crate::core::Update::FocusChanged
[`ChildFocusChanged`]: crate::core::Update::ChildFocusChanged
[`ChildHoveredChanged`]: crate::core::Update::ChildHoveredChanged
[`RequestPanToChild`]: crate::core::Update::RequestPanToChild
[`StartIme`]: crate::app::RenderRootSignal::StartIme
[`EndIme`]: crate::app::RenderRootSignal::EndIme
[disabled]: crate::doc::internals_02_masonry_concepts#disabled
[stashed]: crate::doc::internals_02_masonry_concepts#stashed
[active]: crate::doc::internals_02_masonry_concepts#active
[text focus]: crate::doc::internals_02_masonry_concepts#text-focus
