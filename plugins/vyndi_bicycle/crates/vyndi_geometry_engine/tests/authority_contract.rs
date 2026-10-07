use vyndi_geometry_engine::{
    configuration_control, geometry_for, fork_offset_for, wheel_envelope, AuthorityStatus,
    ConfigurationStatus, FrameSize, ACTIVE_DEVELOPMENT_REV, FROZEN_GEOMETRY_BASELINE_REV,
    GEOMETRY_AUTHORITY_REV,
};

#[test]
fn frozen_rev_538_fit_matrix_is_inherited_by_active_ek75_branch() {
    let cases = [
        (FrameSize::Xs, 520.0, 365.0, 85.0, 450.0, 74.5, 71.0, 518.0, 415.0, 75.0, 55.0),
        (FrameSize::S, 538.0, 376.0, 100.0, 478.0, 74.0, 71.5, 532.0, 415.0, 75.0, 57.5),
        (FrameSize::M, 555.0, 388.0, 120.0, 505.0, 73.7, 72.0, 548.0, 418.0, 75.0, 60.0),
        (FrameSize::L, 578.0, 398.0, 145.0, 535.0, 73.3, 72.3, 563.0, 420.0, 75.0, 63.0),
        (FrameSize::Xl, 602.0, 408.0, 170.0, 565.0, 73.0, 72.5, 578.0, 422.0, 75.0, 66.0),
    ];

    let control = configuration_control();
    assert_eq!(control.frozen_geometry_baseline, FROZEN_GEOMETRY_BASELINE_REV);
    assert_eq!(control.active_development_branch, ACTIVE_DEVELOPMENT_REV);
    assert_eq!(control.active_status, ConfigurationStatus::ActiveDevelopment);
    assert_eq!(GEOMETRY_AUTHORITY_REV, ACTIVE_DEVELOPMENT_REV);

    for (size, stack, reach, ht, st, sta, hta, ett, cs, bb_drop, dss_drop) in cases {
        let g = geometry_for(size);
        assert_eq!(g.authority_revision, ACTIVE_DEVELOPMENT_REV);
        assert_eq!(g.frozen_baseline_revision, FROZEN_GEOMETRY_BASELINE_REV);
        assert_eq!(g.status, AuthorityStatus::ActiveDevelopment);
        assert_eq!(g.stack_mm, stack);
        assert_eq!(g.reach_mm, reach);
        assert_eq!(g.head_tube_length_mm, ht);
        assert_eq!(g.seat_tube_length_mm, st);
        assert_eq!(g.seat_tube_angle_deg, sta);
        assert_eq!(g.head_tube_angle_deg, hta);
        assert_eq!(g.effective_top_tube_mm, ett);
        assert_eq!(g.chainstay_mm, cs);
        assert_eq!(g.bb_drop_mm, bb_drop);
        assert_eq!(g.dss_seatstay_drop_mm, dss_drop);
    }
}

#[test]
fn fork_offsets_are_kept_candidate_not_frozen() {
    let cases = [
        (FrameSize::Xs, 54.8),
        (FrameSize::S, 52.4),
        (FrameSize::M, 50.5),
        (FrameSize::L, 49.9),
        (FrameSize::Xl, 47.8),
    ];

    for (size, value) in cases {
        let offset = fork_offset_for(size);
        assert_eq!(offset.value_mm, value);
        assert_eq!(offset.status, AuthorityStatus::Candidate);
    }
}

#[test]
fn tyre_development_envelope_is_candidate_not_release_geometry() {
    let envelope = wheel_envelope();

    assert_eq!(envelope.status, AuthorityStatus::Candidate);
    assert_eq!(envelope.tyre_width_basis_mm, 35.0);
    assert_eq!(envelope.cad_envelope_width_mm, Some(39.0));
    assert_eq!(envelope.wheel_radius_mm, Some(344.7));
    assert_eq!(envelope.wheel_diameter_mm, Some(689.4));
}
