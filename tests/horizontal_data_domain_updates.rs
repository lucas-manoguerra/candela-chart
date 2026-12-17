use candela_chart::{
    data::LogicalIndex,
    scale::{
        HorizontalDataDomainChange, HorizontalEdgeConstraints, HorizontalViewport,
        HorizontalViewportTransitionSnapshot, LogicalCoordinate, ViewportError,
        VisibleLogicalRange,
    },
};

fn logical(value: f64) -> LogicalCoordinate {
    LogicalCoordinate::new(value).unwrap()
}

fn range(from: f64, to: f64) -> VisibleLogicalRange {
    VisibleLogicalRange::new(logical(from), logical(to)).unwrap()
}

fn viewport() -> HorizontalViewport {
    HorizontalViewport::new(600.0, 6.0, 2.0, LogicalIndex::new(99)).unwrap()
}

fn close(left: f64, right: f64) {
    assert!((left - right).abs() < 1e-10, "{left} != {right}");
}

fn append(new_base: i64, replaced_whitespace: bool) -> HorizontalDataDomainChange {
    HorizontalDataDomainChange::PointsAddedToRight {
        new_base_index: LogicalIndex::new(new_base),
        replaced_whitespace,
    }
}

#[test]
fn visible_latest_bar_follows_right_side_points_by_default() {
    let mut state = viewport();
    let before = state.visible_range().unwrap();

    state.update_data_domain(append(104, false)).unwrap();

    assert_eq!(state.base_index(), LogicalIndex::new(104));
    assert_eq!(state.right_offset(), 2.0);
    close(
        state.visible_range().unwrap().from().get(),
        before.from().get() + 5.0,
    );
    close(
        state.visible_range().unwrap().to().get(),
        before.to().get() + 5.0,
    );
}

#[test]
fn scrolled_away_viewport_keeps_its_logical_range_on_append() {
    let mut state = viewport();
    state.pan_by(-50.0).unwrap();
    let before = state.visible_range().unwrap();

    state.update_data_domain(append(104, false)).unwrap();

    assert_eq!(state.base_index(), LogicalIndex::new(104));
    assert_eq!(state.right_offset(), -53.0);
    assert_eq!(state.visible_range().unwrap(), before);
}

#[test]
fn disabling_shift_on_new_bar_keeps_the_visible_range_in_place() {
    let mut state = viewport();
    let before = state.visible_range().unwrap();
    state.set_shift_visible_range_on_new_bar(false);

    state.update_data_domain(append(104, false)).unwrap();

    assert_eq!(state.right_offset(), -3.0);
    assert_eq!(state.visible_range().unwrap(), before);
}

#[test]
fn whitespace_replacement_does_not_shift_by_default() {
    let mut state = viewport();
    let before = state.visible_range().unwrap();

    state.update_data_domain(append(104, true)).unwrap();

    assert_eq!(state.right_offset(), -3.0);
    assert_eq!(state.visible_range().unwrap(), before);
    assert!(!state.allow_shift_visible_range_on_whitespace_replacement());
}

#[test]
fn whitespace_replacement_can_follow_when_explicitly_allowed() {
    let mut state = viewport();
    let before = state.visible_range().unwrap();
    state.set_allow_shift_visible_range_on_whitespace_replacement(true);

    state.update_data_domain(append(104, true)).unwrap();

    assert_eq!(state.right_offset(), 2.0);
    close(
        state.visible_range().unwrap().from().get(),
        before.from().get() + 5.0,
    );
    close(
        state.visible_range().unwrap().to().get(),
        before.to().get() + 5.0,
    );
}

#[test]
fn partially_visible_latest_bar_counts_as_visible() {
    let mut state = viewport();
    state.set_visible_range(range(88.5, 98.5)).unwrap();
    let before = state.visible_range().unwrap();

    state.update_data_domain(append(100, false)).unwrap();

    assert_eq!(state.right_offset(), -0.5);
    close(
        state.visible_range().unwrap().from().get(),
        before.from().get() + 1.0,
    );
    close(
        state.visible_range().unwrap().to().get(),
        before.to().get() + 1.0,
    );
}

#[test]
fn a_latest_bar_outside_the_strict_visible_range_does_not_follow() {
    let mut state = viewport();
    state.set_visible_range(range(88.0, 98.0)).unwrap();
    let before = state.visible_range().unwrap();

    state.update_data_domain(append(100, false)).unwrap();

    assert_eq!(state.visible_range().unwrap(), before);
}

#[test]
fn left_edge_shift_does_not_apply_append_compensation() {
    let mut state = viewport();
    let before = state.visible_range().unwrap();

    state
        .update_data_domain(HorizontalDataDomainChange::LeftEdgeShifted {
            new_base_index: LogicalIndex::new(100),
        })
        .unwrap();

    assert_eq!(state.right_offset(), 2.0);
    close(
        state.visible_range().unwrap().from().get(),
        before.from().get() + 1.0,
    );
    close(
        state.visible_range().unwrap().to().get(),
        before.to().get() + 1.0,
    );
}

#[test]
fn reset_replaces_the_base_without_append_compensation() {
    let mut state = viewport();

    state
        .update_data_domain(HorizontalDataDomainChange::Reset {
            new_base_index: LogicalIndex::new(49),
        })
        .unwrap();

    assert_eq!(state.base_index(), LogicalIndex::new(49));
    assert_eq!(state.right_offset(), 2.0);
    assert_eq!(state.visible_range().unwrap(), range(-48.0, 51.0));
}

#[test]
fn append_and_left_edge_shift_require_a_newer_base_index() {
    for change in [append(99, false), append(98, false)] {
        let mut state = viewport();
        let original = state;

        assert_eq!(
            state.update_data_domain(change),
            Err(ViewportError::InvalidDataDomainTransition)
        );
        assert_eq!(state, original);
    }
}

#[test]
fn data_update_options_have_upstream_defaults() {
    let state = viewport();

    assert!(state.shift_visible_range_on_new_bar());
    assert!(!state.allow_shift_visible_range_on_whitespace_replacement());
}
#[test]
fn data_update_options_survive_fit_content_and_explicit_range_changes() {
    let mut state = viewport();
    state.set_shift_visible_range_on_new_bar(false);
    state.set_allow_shift_visible_range_on_whitespace_replacement(true);
    let fitted = state.fit_content(LogicalIndex::new(99), 2.0).unwrap();
    state.set_visible_range(fitted).unwrap();
    state.pan_by(0.0).unwrap();

    assert!(!state.shift_visible_range_on_new_bar());
    assert!(state.allow_shift_visible_range_on_whitespace_replacement());

    state.update_data_domain(append(104, false)).unwrap();

    assert_eq!(state.visible_range().unwrap(), fitted);
}

#[test]
fn left_edge_constraint_allows_append_compensation_to_preserve_the_first_visible_point() {
    let mut state = viewport();
    state
        .set_edge_constraints(HorizontalEdgeConstraints::new(true, false))
        .unwrap();
    state.set_shift_visible_range_on_new_bar(false);
    let before = state.visible_range().unwrap();

    state.update_data_domain(append(104, false)).unwrap();

    assert_eq!(state.right_offset(), -3.0);
    assert_eq!(state.visible_range().unwrap(), before);
}

#[test]
fn right_edge_constraint_keeps_the_latest_point_pinned_when_the_domain_grows() {
    let mut state = viewport();
    state
        .set_edge_constraints(HorizontalEdgeConstraints::new(false, true))
        .unwrap();
    let before = state.visible_range().unwrap();

    state.update_data_domain(append(104, false)).unwrap();

    assert_eq!(state.right_offset(), 0.0);
    close(
        state.visible_range().unwrap().from().get(),
        before.from().get() + 5.0,
    );
    close(
        state.visible_range().unwrap().to().get(),
        before.to().get() + 5.0,
    );
}

#[test]
fn invalid_reset_is_transactional() {
    let mut state = viewport();
    let original = state;

    assert!(
        state
            .update_data_domain(HorizontalDataDomainChange::Reset {
                new_base_index: LogicalIndex::new(-1),
            })
            .is_err()
    );
    assert_eq!(state, original);
}

#[test]
fn active_transition_snapshot_is_compensated_with_a_stationary_viewport() {
    let mut state = viewport();
    state.pan_by(-50.0).unwrap();
    let mut transition = Some(state.transition_snapshot());
    let original_spacing = transition.unwrap().bar_spacing();

    state
        .update_data_domain_with_transition(append(104, false), &mut transition)
        .unwrap();

    let snapshot = transition.unwrap();
    assert_eq!(snapshot.right_offset(), -53.0);
    assert_eq!(snapshot.bar_spacing(), original_spacing);
    assert_eq!(state.right_offset(), -53.0);
}

#[test]
fn active_transition_snapshot_is_not_compensated_when_viewport_follows() {
    let mut state = viewport();
    let mut transition = Some(state.transition_snapshot());
    let original = transition;

    state
        .update_data_domain_with_transition(append(104, false), &mut transition)
        .unwrap();

    assert_eq!(state.right_offset(), 2.0);
    assert_eq!(transition, original);
}

#[test]
fn active_transition_snapshot_compensates_multi_index_appends() {
    let mut state = viewport();
    state.set_shift_visible_range_on_new_bar(false);
    let mut transition = Some(state.transition_snapshot());

    state
        .update_data_domain_with_transition(append(106, false), &mut transition)
        .unwrap();

    assert_eq!(state.right_offset(), -5.0);
    assert_eq!(transition.unwrap().right_offset(), -5.0);
}

#[test]
fn domain_update_without_active_transition_keeps_existing_behavior() {
    let mut state = viewport();
    state.set_shift_visible_range_on_new_bar(false);
    let mut transition: Option<HorizontalViewportTransitionSnapshot> = None;

    state
        .update_data_domain_with_transition(append(104, false), &mut transition)
        .unwrap();

    assert_eq!(state.right_offset(), -3.0);
    assert!(transition.is_none());
}

#[test]
fn invalid_append_keeps_viewport_and_transition_snapshot_unchanged() {
    let mut state = viewport();
    state.set_shift_visible_range_on_new_bar(false);
    let original_state = state;
    let mut transition = Some(state.transition_snapshot());
    let original_transition = transition;

    assert_eq!(
        state.update_data_domain_with_transition(append(99, false), &mut transition),
        Err(ViewportError::InvalidDataDomainTransition)
    );

    assert_eq!(state, original_state);
    assert_eq!(transition, original_transition);
}

#[test]
fn left_edge_shift_and_reset_do_not_compensate_transition_snapshot() {
    let mut state = viewport();
    let mut transition = Some(state.transition_snapshot());
    let original = transition;

    state
        .update_data_domain_with_transition(
            HorizontalDataDomainChange::LeftEdgeShifted {
                new_base_index: LogicalIndex::new(104),
            },
            &mut transition,
        )
        .unwrap();
    assert_eq!(transition, original);

    state
        .update_data_domain_with_transition(
            HorizontalDataDomainChange::Reset {
                new_base_index: LogicalIndex::new(49),
            },
            &mut transition,
        )
        .unwrap();
    assert_eq!(transition, original);
}

#[test]
fn whitespace_replacement_policy_controls_transition_snapshot_compensation() {
    let mut stationary = viewport();
    let mut stationary_transition = Some(stationary.transition_snapshot());
    stationary
        .update_data_domain_with_transition(append(104, true), &mut stationary_transition)
        .unwrap();
    assert_eq!(stationary_transition.unwrap().right_offset(), -3.0);

    let mut following = viewport();
    following.set_allow_shift_visible_range_on_whitespace_replacement(true);
    let mut following_transition = Some(following.transition_snapshot());
    let original = following_transition;
    following
        .update_data_domain_with_transition(append(104, true), &mut following_transition)
        .unwrap();
    assert_eq!(following_transition, original);
}

#[test]
fn historical_insertion_after_the_visible_range_keeps_existing_logical_view_fixed() {
    let mut state = viewport();
    state.pan_by(-50.0).unwrap();
    let before = state.visible_range().unwrap();

    state
        .update_data_domain(HorizontalDataDomainChange::HistoricalInsertion {
            insertion_index: LogicalIndex::new(80),
            new_base_index: LogicalIndex::new(104),
        })
        .unwrap();

    assert_eq!(state.base_index(), LogicalIndex::new(104));
    assert_eq!(state.visible_range().unwrap(), before);
    assert_eq!(state.right_offset(), -53.0);
}

#[test]
fn historical_insertion_before_the_visible_range_shifts_the_logical_anchor_with_data() {
    let mut state = viewport();
    let before = state.visible_range().unwrap();

    state
        .update_data_domain(HorizontalDataDomainChange::HistoricalInsertion {
            insertion_index: LogicalIndex::new(1),
            new_base_index: LogicalIndex::new(100),
        })
        .unwrap();

    assert_eq!(state.base_index(), LogicalIndex::new(100));
    assert_eq!(state.right_offset(), 2.0);
    close(
        state.visible_range().unwrap().from().get(),
        before.from().get() + 1.0,
    );
    close(
        state.visible_range().unwrap().to().get(),
        before.to().get() + 1.0,
    );
}

#[test]
fn historical_insertion_inside_the_visible_range_preserves_the_right_data_anchor() {
    let mut state = viewport();
    let before = state.visible_range().unwrap();

    state
        .update_data_domain(HorizontalDataDomainChange::HistoricalInsertion {
            insertion_index: LogicalIndex::new(50),
            new_base_index: LogicalIndex::new(100),
        })
        .unwrap();

    assert_eq!(state.right_offset(), 2.0);
    close(
        state.visible_range().unwrap().to().get(),
        before.to().get() + 1.0,
    );
}

#[test]
fn historical_insertion_compensates_an_active_transition_only_when_it_is_after_view() {
    let mut state = viewport();
    state.pan_by(-50.0).unwrap();
    let mut transition = Some(state.transition_snapshot());
    let original = transition.unwrap();

    state
        .update_data_domain_with_transition(
            HorizontalDataDomainChange::HistoricalInsertion {
                insertion_index: LogicalIndex::new(80),
                new_base_index: LogicalIndex::new(104),
            },
            &mut transition,
        )
        .unwrap();

    assert_eq!(
        transition.unwrap().right_offset(),
        original.right_offset() - 5.0
    );
    assert_eq!(transition.unwrap().bar_spacing(), original.bar_spacing());
}

#[test]
fn invalid_historical_insertion_is_transactional() {
    for change in [
        HorizontalDataDomainChange::HistoricalInsertion {
            insertion_index: LogicalIndex::new(101),
            new_base_index: LogicalIndex::new(100),
        },
        HorizontalDataDomainChange::HistoricalInsertion {
            insertion_index: LogicalIndex::new(50),
            new_base_index: LogicalIndex::new(99),
        },
    ] {
        let mut state = viewport();
        let original = state;
        assert_eq!(
            state.update_data_domain(change),
            Err(ViewportError::InvalidDataDomainTransition)
        );
        assert_eq!(state, original);
    }
}

#[test]
fn historical_insertion_before_or_inside_the_visible_range_does_not_compensate_transition_snapshot()
{
    let mut state = viewport();
    let mut transition = Some(state.transition_snapshot());
    let original = transition.unwrap();

    state
        .update_data_domain_with_transition(
            HorizontalDataDomainChange::HistoricalInsertion {
                insertion_index: LogicalIndex::new(50),
                new_base_index: LogicalIndex::new(100),
            },
            &mut transition,
        )
        .unwrap();

    assert_eq!(transition.unwrap(), original);
}
