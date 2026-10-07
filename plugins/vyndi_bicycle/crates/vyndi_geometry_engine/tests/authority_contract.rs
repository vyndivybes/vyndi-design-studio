use vyndi_geometry_engine::{
    geometry_for, fork_offset_for, wheel_envelope, AuthorityStatus, FrameSize,
    GEOMETRY_AUTHORITY_REV,
};

#[test]
fn frozen_rev_538_geometry_matrix_is_exact() {
    let cases = [
        (FrameSize::Xs, 520.0, 365.0, 85.0, 74.5, 71.0, 518.0, 415.0, 75.0),
        (FrameSize::S, 538.0, 376.0, 100.0, 74.0, 71.5, 532.0, 415.0, 75.0),
        (FrameSize::M, 555.0, 388.0, 120.0, 73.7, 72.0, 548.0, 418.0, 75.0),
        (FrameSize::L, 578.0, 398.0, 145.0, 73.3, 72.3, 563.0, 420.0, 75.0),
        (FrameSize::Xl, 602.0, 408.0, 170.0, 73.0, 72.5, 578.0, 422.0, 75.0),
    ];

    for (size, stack, reach, ht, sta, hta, ett, cs, bb_drop) in cases {
        let g = geometry_for(size);
        assert_eq!(g.authority_revision, GEOMETRY_AUTHORITY_REV);
        assert_eq!(g.status, AuthorityStatus::Frozen);
        assert_eq!(g.stack_mm, stack);
        assert_eq!(g.reach_mm, reach);
        assert_eq!(g.head_tube_length_mm, ht);
        assert_eq!(g.seat_tube_angle_deg, sta);
        assert_eq!(g.head_tube_angle_deg, hta);
        assert_eq!(g.effective_top_tube_mm, ett);
        assert_eq!(g.chainstay_mm, cs);
        assert_eq!(g.bb_drop_mm, bb_drop);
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
fn wheel_envelope_does_not_invent_unresolved_dimensions() {
    let envelope = wheel_envelope();

    assert_eq!(envelope.tyre_width_basis_mm, 35.0);
    assert_eq!(envelope.wheel_diameter_mm, None);
    assert_eq!(envelope.wheel_radius_mm, None);
}
