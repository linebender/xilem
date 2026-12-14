// Copyright 2026 the Xilem Authors
// SPDX-License-Identifier: Apache-2.0

use kurbo::{Affine, Rect};

use crate::core::WidgetId;
use crate::imaging::PaintSink;
use crate::imaging::record::{Scene, replay_transformed};

/// Snapshot of Masonry's current visual layers in painter order.
///
/// Hosts can replay the scene layers into a paint sink or handle individual layers
/// themselves.
#[derive(Debug)]
pub struct VisualLayerPlan {
    /// Layers in painter order, back to front.
    pub layers: Vec<VisualLayer>,
}

impl VisualLayerPlan {
    /// Replay scene layers in window coordinates, skipping external placeholders.
    pub fn replay_into<S>(&self, sink: &mut S)
    where
        S: PaintSink + ?Sized,
    {
        self.replay_transformed(sink, Affine::IDENTITY);
    }

    /// Replay scene layers in painter order, mapping window coordinates into the target.
    ///
    /// The host transform applies after each layer's local transform. External placeholders
    /// are skipped, as in [`Self::replay_into`].
    pub fn replay_transformed<S>(&self, sink: &mut S, transform: Affine)
    where
        S: PaintSink + ?Sized,
    {
        for layer in &self.layers {
            if let VisualLayerKind::Scene(scene) = &layer.kind {
                replay_transformed(scene, sink, transform * layer.transform);
            }
        }
    }

    /// The first scene layer, if one exists.
    ///
    /// In the current compatibility model, this is the first scene layer that
    /// flattened consumers treat as the base scene.
    pub fn root_layer(&self) -> Option<&VisualLayer> {
        self.layers
            .iter()
            .find(|layer| matches!(layer.kind, VisualLayerKind::Scene(_)))
    }

    /// All scene layers after the first one, in painter order.
    ///
    /// In the current compatibility model, these are replayed after the root layer
    /// in painter order. External placeholders are skipped.
    pub fn overlay_layers(&self) -> impl Iterator<Item = &VisualLayer> {
        let mut saw_root_scene = false;
        self.layers.iter().filter(move |layer| match layer.kind {
            VisualLayerKind::Scene(_) if !saw_root_scene => {
                saw_root_scene = true;
                false
            }
            VisualLayerKind::Scene(_) => true,
            VisualLayerKind::External { .. } => false,
        })
    }
}

/// A single visual layer in Masonry's paint output.
///
/// The retained scene is stored in layer-local coordinates. Apply [`transform`](Self::transform)
/// to composite it into window space. The root layer uses the identity transform.
#[derive(Debug)]
pub struct VisualLayer {
    /// The visual content represented by this layer.
    pub kind: VisualLayerKind,
    /// Transform from layer-local space to window space.
    pub transform: Affine,
    /// The widget that requested this layer boundary.
    pub widget_id: WidgetId,
}

/// The content represented by a visual layer.
#[derive(Debug)]
pub enum VisualLayerKind {
    /// Retained Masonry scene content in layer-local coordinates.
    Scene(Scene),
    /// A placeholder for externally realized content.
    ///
    /// The `bounds` are expressed in layer-local coordinates and should be transformed
    /// by the layer's [`VisualLayer::transform`] into window space.
    External {
        /// Placeholder bounds in layer-local coordinates.
        bounds: Rect,
    },
}

#[cfg(test)]
mod tests {
    use super::{VisualLayer, VisualLayerKind, VisualLayerPlan};
    use crate::core::WidgetId;
    use crate::imaging::Painter;
    use crate::imaging::record::{Scene, replay_transformed};
    use kurbo::{Affine, Rect};
    use peniko::Color;

    fn filled_scene(rect: Rect, color: Color) -> Scene {
        let mut scene = Scene::new();
        Painter::new(&mut scene).fill_rect(rect, color);
        scene
    }

    #[test]
    fn replay_into_replays_layers_in_window_space() {
        let root_scene = filled_scene(Rect::new(0.0, 0.0, 10.0, 10.0), Color::from_rgb8(255, 0, 0));
        let overlay_scene =
            filled_scene(Rect::new(0.0, 0.0, 4.0, 4.0), Color::from_rgb8(0, 0, 255));

        let plan = VisualLayerPlan {
            layers: vec![
                VisualLayer {
                    kind: VisualLayerKind::Scene(root_scene.clone()),
                    transform: Affine::IDENTITY,
                    widget_id: WidgetId::next(),
                },
                VisualLayer {
                    kind: VisualLayerKind::External {
                        bounds: Rect::new(10.0, 0.0, 20.0, 10.0),
                    },
                    transform: Affine::IDENTITY,
                    widget_id: WidgetId::next(),
                },
                VisualLayer {
                    kind: VisualLayerKind::Scene(overlay_scene.clone()),
                    transform: Affine::translate((20.0, 5.0)),
                    widget_id: WidgetId::next(),
                },
            ],
        };

        let mut actual = Scene::new();
        plan.replay_into(&mut actual);

        let mut expected = Scene::new();
        replay_transformed(&root_scene, &mut expected, Affine::IDENTITY);
        replay_transformed(
            &overlay_scene,
            &mut expected,
            Affine::translate((20.0, 5.0)),
        );

        assert_eq!(actual, expected);

        // Device scaling must also scale the translation of the overlay.
        let host = Affine::translate((3.0, 7.0)) * Affine::scale(2.0);
        let mut transformed = Scene::new();
        plan.replay_transformed(&mut transformed, host);
        let mut flattened = Scene::new();
        replay_transformed(&expected, &mut flattened, host);
        assert_eq!(transformed, flattened);
    }

    #[test]
    fn scene_layer_helpers_skip_external_placeholders() {
        let root_scene = filled_scene(Rect::new(0.0, 0.0, 10.0, 10.0), Color::from_rgb8(255, 0, 0));
        let overlay_scene =
            filled_scene(Rect::new(0.0, 0.0, 4.0, 4.0), Color::from_rgb8(0, 0, 255));

        let plan = VisualLayerPlan {
            layers: vec![
                VisualLayer {
                    kind: VisualLayerKind::Scene(root_scene),
                    transform: Affine::IDENTITY,
                    widget_id: WidgetId::next(),
                },
                VisualLayer {
                    kind: VisualLayerKind::External {
                        bounds: Rect::new(10.0, 0.0, 20.0, 10.0),
                    },
                    transform: Affine::IDENTITY,
                    widget_id: WidgetId::next(),
                },
                VisualLayer {
                    kind: VisualLayerKind::Scene(overlay_scene),
                    transform: Affine::translate((20.0, 5.0)),
                    widget_id: WidgetId::next(),
                },
            ],
        };

        assert!(matches!(
            plan.root_layer().map(|layer| &layer.kind),
            Some(VisualLayerKind::Scene(_))
        ));
        let overlays: Vec<_> = plan.overlay_layers().collect();
        assert_eq!(overlays.len(), 1);
        assert!(matches!(overlays[0].kind, VisualLayerKind::Scene(_)));
    }
}
