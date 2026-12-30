// Copyright 2024 the Xilem Authors
// SPDX-License-Identifier: Apache-2.0

//! Tests that [`AnyView`] has the correct routing behaviour

use xilem_core::MessageResult;
use xilem_core::testing::{
    CoreTestHarness, Operation, OperationView, TestAction, TestCtx, TestElement, assert_action,
};
use xilem_core::views::AnyView;

type AnyNoopView = dyn AnyView<(), TestAction, TestCtx, TestElement>;

#[test]
fn messages_to_inner_view() {
    let view: Box<AnyNoopView> = Box::new(OperationView::<0>(0));

    let mut harness = CoreTestHarness::build(view);
    assert_eq!(harness.element.operations, &[Operation::Build(0)]);

    let res = harness.message(harness.element.view_path.clone(), ());
    assert_action(res, 0);
}

#[test]
fn message_after_rebuild() {
    let view: Box<AnyNoopView> = Box::new(OperationView::<0>(0));

    let mut harness = CoreTestHarness::build(view);
    let path = harness.element.view_path.clone();

    let view2: Box<AnyNoopView> = Box::new(OperationView::<0>(1));
    harness.rebuild(view2);
    assert_eq!(
        harness.element.operations,
        &[Operation::Build(0), Operation::Rebuild { from: 0, to: 1 }]
    );

    let result = harness.message(path, ());
    assert_action(result, 1);
}

#[test]
fn no_message_after_stale() {
    let view: Box<AnyNoopView> = Box::new(OperationView::<0>(0));

    let mut harness = CoreTestHarness::build(view);
    let path = harness.element.view_path.clone();

    let view2: Box<AnyNoopView> = Box::new(OperationView::<1>(1));
    harness.rebuild(view2);
    assert_eq!(
        harness.element.operations,
        &[
            Operation::Build(0),
            Operation::Teardown(0),
            Operation::Replace(1)
        ]
    );

    let result = harness.message(path, ());
    assert!(matches!(result, MessageResult::Stale));
}

#[test]
fn no_message_after_stale_then_same_type() {
    let view: Box<AnyNoopView> = Box::new(OperationView::<0>(0));
    let mut harness = CoreTestHarness::build(view);
    let path = harness.element.view_path.clone();

    let view2: Box<AnyNoopView> = Box::new(OperationView::<1>(1));
    harness.rebuild(view2);
    assert_eq!(
        harness.element.operations,
        &[
            Operation::Build(0),
            Operation::Teardown(0),
            Operation::Replace(1)
        ]
    );

    let view3: Box<AnyNoopView> = Box::new(OperationView::<0>(2));
    harness.rebuild(view3);
    assert_eq!(
        harness.element.operations,
        &[
            Operation::Build(0),
            Operation::Teardown(0),
            Operation::Replace(1),
            Operation::Teardown(1),
            Operation::Replace(2)
        ]
    );

    let result = harness.message(path, ());
    assert!(matches!(result, MessageResult::Stale));
}
