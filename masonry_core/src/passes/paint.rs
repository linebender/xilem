// Copyright 2024 the Xilem Authors
// SPDX-License-Identifier: Apache-2.0

use std::collections::HashMap;

use kurbo::{Affine, Line, Stroke};
use peniko::{Color, Fill};
use tracing::{error, info_span, trace};
use tree_arena::ArenaMut;

use crate::app::{RenderRoot, RenderRootState, VisualLayer, VisualLayerKind, VisualLayerPlan};
use crate::core::{
    DefaultProperties, PaintCtx, PropertiesRef, PropertyArena, Widget, WidgetArenaNode, WidgetId,
};
use crate::imaging::record::{Clip, Geometry, Scene};
use crate::imaging::{PaintSink, Painter};
use crate::passes::{enter_span_if, recurse_on_children};
use crate::util::get_debug_color;

// --- MARK: PAINT WIDGET
fn paint_widget(
    global_state: &mut RenderRootState,
    default_properties: &DefaultProperties,
    property_arena: &PropertyArena,
    full_scene: &mut Scene,
    scene_cache: &mut HashMap<WidgetId, (Scene, Scene, Scene)>,
    window_to_layer_transform: &Affine,
    node: ArenaMut<'_, WidgetArenaNode>,
) {
    let mut children = node.children;
    let widget = &mut *node.item.widget;
    let state = &mut node.item.state;
    let properties = &mut node.item.properties;
    let class_set = &node.item.class_set;
    let id = state.id;

    let trace = global_state.trace.paint;
    let _span = enter_span_if(trace, state);

    // Note: At this point we could short-circuit if is_stashed is true,
    // but we deliberately avoid doing that to avoid creating zombie flags.
    // (See WidgetState doc.)
    let is_stashed = state.is_stashed;

    // TODO - Handle damage regions
    // https://github.com/linebender/xilem/issues/789

    if (state.request_pre_paint || state.request_paint || state.request_post_paint) && !is_stashed {
        if trace {
            trace!("Painting widget '{}' {}", widget.short_type_name(), id);
        }

        let stack = property_arena.get(state.property_stack_id, widget.type_id());
        let mut ctx = PaintCtx {
            global_state,
            widget_state: state,
            children: children.reborrow_mut(),
        };
        let props = PropertiesRef {
            local: properties,
            default_map: default_properties.for_widget(widget.type_id()),
            stack,
            class_set,
        };

        // TODO - Reserve scene
        // https://github.com/linebender/xilem/issues/524
        let (pre_scene, scene, post_scene) = scene_cache.entry(id).or_default();
        if ctx.widget_state.request_pre_paint {
            pre_scene.clear();
            let sink_dyn: &mut dyn PaintSink = pre_scene;
            let mut painter = Painter::new(sink_dyn);
            widget.pre_paint(&mut ctx, &props, &mut painter);
            validate(id, widget, "pre_paint()", &pre_scene);
        }
        if ctx.widget_state.request_paint {
            scene.clear();
            let sink_dyn: &mut dyn PaintSink = scene;
            let mut painter = Painter::new(sink_dyn);
            widget.paint(&mut ctx, &props, &mut painter);
            validate(id, widget, "paint()", &scene);
        }
        if ctx.widget_state.request_post_paint {
            post_scene.clear();
            let sink_dyn: &mut dyn PaintSink = post_scene;
            let mut painter = Painter::new(sink_dyn);
            widget.post_paint(&mut ctx, &props, &mut painter);
            validate(id, widget, "post_paint()", &post_scene);
        }
    }

    state.request_pre_paint = false;
    state.request_paint = false;
    state.request_post_paint = false;
    state.needs_paint = false;

    let border_box_to_layer_transform = *window_to_layer_transform * state.window_transform;
    let content_box_to_layer_transform =
        border_box_to_layer_transform.pre_translate(state.border_box_translation());
    let has_clip = state.clip_path.is_some();

    if !is_stashed {
        let Some((pre_scene, scene, _)) = &mut scene_cache.get(&id) else {
            debug_panic!(
                "Error in paint pass: scene should have been cached earlier in this function."
            );
            return;
        };

        full_scene.append_transformed(pre_scene, content_box_to_layer_transform);

        if let Some(clip) = state.clip_path {
            // The clip path is stored in border-box space, so need to use that transform.
            full_scene.push_clip(Clip::Fill {
                transform: border_box_to_layer_transform,
                shape: Geometry::Rect(clip),
                fill_rule: Fill::NonZero,
            });
        }

        full_scene.append_transformed(scene, content_box_to_layer_transform);
    }

    let parent_state = &mut *state;
    recurse_on_children(id, widget, children, |mut node| {
        // TODO: We could skip painting children outside the parent clip path.
        // There's a few things to consider if we do:
        // - Some widgets can paint outside of their border-box.
        // - Once we implement compositor layers, we may want to paint outside of the clip path anyway in anticipation of user scrolling.
        // - We still want to reset needs_paint and request_paint flags.
        paint_widget(
            global_state,
            default_properties,
            property_arena,
            full_scene,
            scene_cache,
            window_to_layer_transform,
            node.reborrow_mut(),
        );
        parent_state.merge_up(&mut node.item.state);
    });

    if !is_stashed {
        if global_state.debug_paint {
            // Draw the global axis aligned bounding rect of the widget
            const BORDER_WIDTH: f64 = 1.0;
            let color = get_debug_color(id.to_raw());
            let rect = state.bounding_box.inset(BORDER_WIDTH / -2.0);
            let border_style = Stroke::new(BORDER_WIDTH);
            let mut painter = Painter::new(full_scene);
            painter.stroke(rect, &border_style, color).draw();

            // Draw the widget's explicit baselines
            let mut draw_baseline = |baseline| {
                let border_box = state.border_box();
                let line = Line::new((border_box.x0, baseline), (border_box.x1, baseline));
                let baseline_style = Stroke::new(1.0).with_dashes(0., [4.0, 4.0]);
                painter
                    .stroke(line, &baseline_style, color)
                    .transform(border_box_to_layer_transform)
                    .draw();
            };
            if !state.first_baseline.is_nan() {
                draw_baseline(state.first_baseline);
            }
            if !state.last_baseline.is_nan() && state.last_baseline != state.first_baseline {
                draw_baseline(state.last_baseline);
            }
        }

        if has_clip {
            full_scene.pop_clip();
        }

        let Some((_, _, post_scene)) = &mut scene_cache.get(&id) else {
            debug_panic!(
                "Error in paint pass: scene should have been cached earlier in this function."
            );
            return;
        };

        full_scene.append_transformed(post_scene, content_box_to_layer_transform);

        if global_state.inspector_state.hovered_widget == Some(id) {
            const HOVER_FILL_COLOR: Color = Color::from_rgba8(60, 60, 250, 100);
            let rect = state.border_box();
            Painter::new(full_scene)
                .fill(rect, HOVER_FILL_COLOR)
                .transform(border_box_to_layer_transform)
                .draw();
        }
    }
}

fn validate(id: WidgetId, widget: &dyn Widget, method_name: &str, scene: &Scene) {
    if cfg!(not(debug_assertions)) {
        return;
    }
    let name = widget.short_type_name();
    if let Err(err) = scene.validate() {
        error!("Error in '{name}' {id}: {method_name} method created invalid scene: {err}");
    }
}

// --- MARK: PAINT SUBWINDOW
/// Paint a single subwindow's widget subtree into `target_scene`.
///
/// This is a helper that handles the split borrows needed to access
/// `global_state`, `default_properties`, and `widget_arena` simultaneously.
fn paint_subwindow(
    root: &mut RenderRoot,
    full_scene: &mut Scene,
    scene_cache: &mut HashMap<WidgetId, (Scene, Scene, Scene)>,
    root_id: WidgetId,
    layer_widget_id: WidgetId,
) {
    // Get the layer child from the arena, then pass split borrows to paint_widget.
    let root_node = root.widget_arena.get_node_mut(root_id);
    let Some(subwindow_node) = root_node.children.into_item_mut(layer_widget_id) else {
        debug_panic!(
            "Error in paint pass: cannot find layer child {layer_widget_id:?} in LayerStack"
        );
        return;
    };

    let window_to_subwindow_transform = subwindow_node.item.state.window_transform.inverse();

    paint_widget(
        &mut root.global_state,
        &root.property_arena.default_properties,
        &root.property_arena,
        full_scene,
        scene_cache,
        &window_to_subwindow_transform,
        subwindow_node,
    );
}

// --- MARK: ROOT
/// See the [passes documentation](crate::doc::pass_system#render-passes).
pub(crate) fn run_paint_pass(root: &mut RenderRoot) -> VisualLayerPlan {
    let _span = info_span!("paint").entered();

    // TODO - This is a bit of a hack until we refactor widget tree mutation.
    // This should be removed once remove_child is exclusive to MutateCtx.
    let mut scene_cache = std::mem::take(&mut root.global_state.scene_cache);

    let root_id = root.root_id();
    let layer_root_ids = root.subwindow_root_ids();

    let mut layers = Vec::new();

    // Clear the SubwindowStack's own paint flags (its paint is a no-op).
    {
        let root_node = root.widget_arena.get_node_mut(root_id);
        let state = &mut root_node.item.state;
        state.request_pre_paint = false;
        state.request_paint = false;
        state.request_post_paint = false;
        state.needs_paint = false;
    }

    for (idx, &layer_widget_id) in layer_root_ids.iter().enumerate() {
        let transform = if idx == 0 {
            Affine::IDENTITY
        } else {
            root.widget_arena
                .get_state(layer_widget_id)
                .window_transform
        };

        // TODO - Reserve scene
        // https://github.com/linebender/xilem/issues/524
        let mut full_scene = Scene::new();
        paint_subwindow(
            root,
            &mut full_scene,
            &mut scene_cache,
            root_id,
            layer_widget_id,
        );
        layers.push(VisualLayer {
            kind: VisualLayerKind::Scene(full_scene),
            transform,
            widget_id: layer_widget_id,
        });
    }

    root.global_state.scene_cache = scene_cache;

    VisualLayerPlan { layers }
}
