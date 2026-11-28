// Copyright 2018 the Xilem Authors and the Druid Authors
// SPDX-License-Identifier: Apache-2.0

//! Simple calculator.

// On Windows platform, don't show a console when opening the app.
#![cfg_attr(not(test), windows_subsystem = "windows")]
#![allow(
    variant_size_differences,
    clippy::single_match,
    reason = "Don't matter for example code"
)]

use std::str::FromStr;

use masonry::app::RenderRoot;
use masonry::core::{
    CollectionWidget, DefaultProperties, ErasedAction, NewWidget, Property, PropertySet,
    PropertyStack, Selector, StyleProperty, Widget, WidgetId, WidgetTag,
};
use masonry::dpi::LogicalSize;
use masonry::layout::AsUnit;
use masonry::peniko::Color;
use masonry::peniko::color::AlphaColor;
use masonry::properties::types::CrossAxisAlignment;
use masonry::properties::{Background, BorderColor, BorderWidth, Gap, Padding};
use masonry::theme::default_property_set;
use masonry::widgets::{Button, ButtonPress, Flex, Grid, GridParams, Label};
use masonry_winit::app::{AppDriver, DriverCtx, NewWindow, WindowId};
use masonry_winit::winit::window::Window;

#[derive(Clone)]
struct CalcState {
    /// The number displayed. Generally a valid float.
    value: String,
    operand: f64,
    operator: char,
    in_num: bool,
    window_id: WindowId,
}

#[derive(Clone, Copy, Debug)]
/// The Action type for `CalcButton`
enum CalcAction {
    Digit(u8),
    Op(char),
    None,
}

// We use CalcAction as a property and store it alongside buttons
impl Property for CalcAction {
    fn static_default() -> &'static Self {
        &Self::None
    }
}

impl Default for CalcAction {
    fn default() -> Self {
        *Property::static_default()
    }
}

// ---

impl CalcState {
    fn new() -> Self {
        Self {
            value: "0".to_string(),
            operand: 0.0,
            operator: 'C',
            in_num: false,
            window_id: WindowId::next(),
        }
    }

    fn digit(&mut self, digit: u8) {
        if !self.in_num {
            self.value.clear();
            self.in_num = true;
        }
        let ch = (b'0' + digit) as char;
        self.value.push(ch);
    }

    fn display(&mut self) {
        self.value = self.operand.to_string();
    }

    fn compute(&mut self) {
        if self.in_num {
            let operand2 = self.value.parse().unwrap_or(0.0);
            let result = match self.operator {
                '+' => Some(self.operand + operand2),
                '−' => Some(self.operand - operand2),
                '×' => Some(self.operand * operand2),
                '÷' => Some(self.operand / operand2),
                _ => None,
            };
            if let Some(result) = result {
                self.operand = result;
                self.display();
                self.in_num = false;
            }
        }
    }

    fn op(&mut self, op: char) {
        match op {
            '+' | '−' | '×' | '÷' | '=' => {
                self.compute();
                self.operand = self.value.parse().unwrap_or(0.0);
                self.operator = op;
                self.in_num = false;
            }
            '±' => {
                if self.in_num {
                    if self.value.starts_with('−') {
                        self.value = self.value[3..].to_string();
                    } else {
                        self.value = ["−", &self.value].concat();
                    }
                } else {
                    self.operand = -self.operand;
                    self.display();
                }
            }
            '.' => {
                if !self.in_num {
                    self.value = "0".to_string();
                    self.in_num = true;
                }
                if self.value.find('.').is_none() {
                    self.value.push('.');
                }
            }
            'c' => {
                self.value = "0".to_string();
                self.in_num = false;
            }
            'C' => {
                self.value = "0".to_string();
                self.operator = 'C';
                self.in_num = false;
            }
            '⌫' => {
                if self.in_num {
                    self.value.pop();
                    if self.value.is_empty() || self.value == "−" {
                        self.value = "0".to_string();
                        self.in_num = false;
                    }
                }
            }
            _ => unreachable!(),
        }
    }

    fn ui_update(
        &mut self,
        render_root: &mut RenderRoot,
        widget_id: WidgetId,
        action: ErasedAction,
    ) {
        let Some(source) = render_root.get_widget(widget_id) else {
            return;
        };
        let Some(button) = source.downcast::<Button>() else {
            return;
        };
        let Ok(_action) = action.downcast::<ButtonPress>() else {
            return;
        };

        match button.get_prop::<CalcAction>() {
            CalcAction::Digit(digit) => self.digit(*digit),
            CalcAction::Op(op) => self.op(*op),
            CalcAction::None => (),
        }

        render_root.edit_main_subwindow(|mut root| {
            let mut grid = root.downcast();
            let mut flex = Grid::get_mut(&mut grid, 0);
            let mut flex = flex.downcast();
            let mut label = Flex::get_mut(&mut flex, 1);
            let mut label = label.downcast::<Label>();
            Label::set_text(&mut label, &*self.value);
        });
    }
}

impl AppDriver for CalcState {
    fn on_action(
        &mut self,
        window_id: WindowId,
        ctx: &mut DriverCtx<'_>,
        widget_id: WidgetId,
        action: ErasedAction,
    ) {
        debug_assert_eq!(window_id, self.window_id, "unknown window");

        self.ui_update(ctx.render_root(window_id), widget_id, action);
    }
}

// ---

fn op_button_with_label(op: char, label: String) -> NewWidget<Button> {
    let button = Button::new(
        Label::new(label)
            .with_style(StyleProperty::FontSize(24.))
            .prepare(),
    );
    let mut button = NewWidget::new(button).with_props(CalcAction::Op(op));
    button.classes.insert("op_button".to_string());

    button
}

fn op_button(op: char) -> NewWidget<Button> {
    op_button_with_label(op, op.to_string())
}

fn digit_button(digit: u8) -> NewWidget<Button> {
    let button = Button::new(
        Label::new(format!("{digit}"))
            .with_style(StyleProperty::FontSize(24.))
            .prepare(),
    );

    let mut button = NewWidget::new(button).with_props(CalcAction::Digit(digit));
    button.classes.insert("digit_button".to_string());

    button
}

const BTN_1: WidgetTag<Button> = WidgetTag::named("btn-1");
const BTN_2: WidgetTag<Button> = WidgetTag::named("btn-2");
const BTN_PLUS: WidgetTag<Button> = WidgetTag::named("btn-plus");
const BTN_EQUALS: WidgetTag<Button> = WidgetTag::named("btn-equals");

/// Build the widget tree
pub fn build_calc() -> NewWidget<impl Widget> {
    let display = Label::new(String::new()).with_style(StyleProperty::FontSize(32.));
    let display = Flex::column()
        .with_spacer(1.)
        .with_fixed(display.prepare())
        .with_spacer(1.)
        .cross_axis_alignment(CrossAxisAlignment::End);

    let root_widget = Grid::with_dimensions(4, 6)
        .with(display.prepare(), GridParams::pos(0, 0).with_span(4, 1))
        .with(
            op_button_with_label('c', "CE".to_string()),
            GridParams::pos(0, 1),
        )
        .with(op_button('C'), GridParams::pos(1, 1))
        .with(op_button('⌫'), GridParams::pos(2, 1))
        .with(op_button('÷'), GridParams::pos(3, 1))
        .with(digit_button(7), GridParams::pos(0, 2))
        .with(digit_button(8), GridParams::pos(1, 2))
        .with(digit_button(9), GridParams::pos(2, 2))
        .with(op_button('×'), GridParams::pos(3, 2))
        .with(digit_button(4), GridParams::pos(0, 3))
        .with(digit_button(5), GridParams::pos(1, 3))
        .with(digit_button(6), GridParams::pos(2, 3))
        .with(op_button('−'), GridParams::pos(3, 3))
        .with(digit_button(1).with_tag(BTN_1), GridParams::pos(0, 4))
        .with(digit_button(2).with_tag(BTN_2), GridParams::pos(1, 4))
        .with(digit_button(3), GridParams::pos(2, 4))
        .with(op_button('+').with_tag(BTN_PLUS), GridParams::pos(3, 4))
        .with(op_button('±'), GridParams::pos(0, 5))
        .with(digit_button(0), GridParams::pos(1, 5))
        .with(op_button('.'), GridParams::pos(2, 5))
        .with(op_button('=').with_tag(BTN_EQUALS), GridParams::pos(3, 5));

    NewWidget::new(root_widget).with_props(
        PropertySet::new()
            .with(Background::Color(AlphaColor::from_str("#794869").unwrap()))
            .with(Padding::all(2.px()))
            .with(Gap::new(1.px())),
    )
}

fn custom_property_set() -> DefaultProperties {
    const BLUE: Color = Color::from_rgb8(0x00, 0x8d, 0xdd);
    const LIGHT_BLUE: Color = Color::from_rgb8(0x5c, 0xc4, 0xff);
    const GRAY: Color = Color::from_rgb8(0x3a, 0x3a, 0x3a);
    const LIGHT_GRAY: Color = Color::from_rgb8(0x71, 0x71, 0x71);

    let mut default_properties = default_property_set();

    let mut stack = PropertyStack::new();
    stack.push_layer(
        Selector::classes(&["op_button"]),
        PropertySet::new()
            .with(Background::Color(BLUE))
            .with(BorderColor::new(Color::TRANSPARENT))
            .with(BorderWidth::all(2.px())),
    );
    stack.push_layer(
        Selector::classes(&["op_button"]).with_active(true),
        PropertySet::new().with(Background::Color(LIGHT_BLUE)),
    );
    stack.push_layer(
        Selector::classes(&["digit_button"]),
        PropertySet::new()
            .with(Background::Color(GRAY))
            .with(BorderColor::new(Color::TRANSPARENT))
            .with(BorderWidth::all(2.px())),
    );
    stack.push_layer(
        Selector::classes(&["digit_button"]).with_active(true),
        PropertySet::new().with(Background::Color(LIGHT_GRAY)),
    );
    stack.push_layer(
        Selector::new().with_hovered(true),
        PropertySet::new().with(BorderColor::new(Color::WHITE)),
    );
    default_properties.insert_stack::<Button>(stack);

    default_properties
}

fn main() {
    let window_size = LogicalSize::new(223., 300.);

    let window_attributes = Window::default_attributes()
        .with_title("Simple Calculator")
        .with_resizable(true)
        .with_min_inner_size(window_size);

    let calc_state = CalcState::new();

    let event_loop = masonry_winit::app::EventLoop::with_user_event()
        .build()
        .unwrap();
    masonry_winit::app::run_with(
        event_loop,
        vec![NewWindow::new_with_id(
            calc_state.window_id,
            window_attributes,
            build_calc().erased(),
        )],
        calc_state,
        custom_property_set(),
    )
    .unwrap();
}

// --- MARK: TESTS
#[cfg(test)]
mod tests {
    use masonry::core::PointerButton;
    use masonry_testing::{TestHarness, TestHarnessParams, assert_render_snapshot};

    use super::*;

    #[test]
    fn screenshot_test() {
        let mut state = CalcState::new();
        let mut harness = TestHarness::create_with(
            custom_property_set(),
            build_calc(),
            TestHarnessParams::default(),
        );
        assert_render_snapshot!(harness, "example_calc_masonry_initial");

        let mut click_and_assert = |harness: &mut TestHarness<_>, tag: WidgetTag<Button>| {
            let button = harness.get_widget(tag);
            let id = button.id();
            harness.mouse_click_on(tag, Some(PointerButton::Primary));
            state.ui_update(
                harness.render_root(),
                id,
                Box::new(ButtonPress {
                    button: Some(PointerButton::Primary),
                }),
            );
            assert_eq!(
                harness.pop_action::<ButtonPress>(),
                Some((
                    ButtonPress {
                        button: Some(PointerButton::Primary),
                    },
                    id,
                ))
            );
        };

        click_and_assert(&mut harness, BTN_1);
        assert_render_snapshot!(harness, "example_calc_masonry_after_1");
        click_and_assert(&mut harness, BTN_PLUS);
        click_and_assert(&mut harness, BTN_2);
        click_and_assert(&mut harness, BTN_EQUALS);

        // shows 3
        assert_render_snapshot!(harness, "example_calc_masonry_after_1_plus_2_equals");
    }

    #[test]
    fn screenshot_test_scaled() {
        let mut params = TestHarnessParams::default();
        params.scale_factor = 2.0;
        params.max_screenshot_size = 16 * TestHarnessParams::KIBIBYTE;
        let mut harness = TestHarness::create_with(custom_property_set(), build_calc(), params);
        assert_render_snapshot!(harness, "example_calc_masonry_scaled");
    }
}
