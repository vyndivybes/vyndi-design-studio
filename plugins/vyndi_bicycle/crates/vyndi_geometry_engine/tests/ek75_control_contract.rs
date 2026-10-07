use vyndi_geometry_engine::{
    configuration_control, ek75_down_tube_axis, ek75_down_tube_spec, fork_development_for,
    geometry_for, k75_profile_points, reference_skeleton, wheel_envelope, AuthorityStatus,
    ConfigurationStatus, FrameSize,
    ACTIVE_DEVELOPMENT_REV, FROZEN_GEOMETRY_BASELINE_REV, GEOMETRY_AUTHORITY_REV,
};

fn close(a: f64, b: f64) {
    assert!((a - b).abs() < 1.0e-6, "{a} != {b}");
}

#[test]
fn configuration_keeps_frozen_fit_baseline_and_active_ek75_branch_distinct() {
    let control = configuration_control();

    assert_eq!(control.frozen_geometry_baseline, FROZEN_GEOMETRY_BASELINE_REV);
    assert_eq!(control.active_development_branch, ACTIVE_DEVELOPMENT_REV);
    assert_eq!(control.active_status, ConfigurationStatus::ActiveDevelopment);
    assert_eq!(control.release_status, ConfigurationStatus::NotReleased);
    assert_eq!(GEOMETRY_AUTHORITY_REV, ACTIVE_DEVELOPMENT_REV);
}

#[test]
fn ek75_preserves_frozen_fit_datums_but_adds_controlled_development_fields() {
    let m = geometry_for(FrameSize::M);

    assert_eq!(m.authority_revision, ACTIVE_DEVELOPMENT_REV);
    assert_eq!(m.frozen_baseline_revision, FROZEN_GEOMETRY_BASELINE_REV);
    assert_eq!(m.status, AuthorityStatus::ActiveDevelopment);
    assert_eq!(m.stack_mm, 555.0);
    assert_eq!(m.reach_mm, 388.0);
    assert_eq!(m.seat_tube_length_mm, 505.0);
    assert_eq!(m.dss_seatstay_drop_mm, 60.0);
}

#[test]
fn development_tyre_envelope_is_traceable_not_unresolved() {
    let tyre = wheel_envelope();

    assert_eq!(tyre.status, AuthorityStatus::Candidate);
    assert_eq!(tyre.tyre_width_basis_mm, 35.0);
    assert_eq!(tyre.cad_envelope_width_mm, Some(39.0));
    assert_eq!(tyre.wheel_radius_mm, Some(344.7));
    assert_eq!(tyre.wheel_diameter_mm, Some(689.4));
}

#[test]
fn fork_ac_is_size_specific_development_input() {
    let m = fork_development_for(FrameSize::M);
    close(m.datum_derived_direct_ac_mm, 403.3);
    close(m.cad_study_min_mm, 403.0);
    close(m.cad_study_max_mm, 403.0);
    close(m.offset_mm, 50.5);
    assert_eq!(m.status, AuthorityStatus::Candidate);

    let l = fork_development_for(FrameSize::L);
    close(l.cad_study_min_mm, 400.0);
    close(l.cad_study_max_mm, 401.0);
}

#[test]
fn k75_down_tube_section_and_junction_rule_are_exact() {
    let k75 = ek75_down_tube_spec();

    close(k75.retained_chord_mm, 62.0);
    close(k75.max_lateral_thickness_mm, 17.7);
    close(k75.truncation_ratio, 0.75);
    close(k75.parent_chord_mm, 82.66666666666667);
    close(k75.nominal_trailing_face_mm, 9.21);
    close(k75.junction_offset_nominal_mm, 8.0);
    close(k75.junction_offset_min_mm, 6.0);
    close(k75.junction_offset_max_mm, 10.0);
    close(k75.static_tyre_gap_min_mm, 7.0);
    close(k75.preferred_tyre_gap_min_mm, 10.0);
    close(k75.preferred_tyre_gap_max_mm, 12.0);
}

#[test]
fn k75_profile_is_closed_and_retains_the_62mm_kamm_chord() {
    let points = k75_profile_points(24).unwrap();

    assert!(points.len() >= 48);
    let first = points.first().unwrap();
    let last = points.last().unwrap();
    close(first[0], last[0]);
    close(first[1], last[1]);

    let min_x = points.iter().map(|p| p[0]).fold(f64::INFINITY, f64::min);
    let max_x = points.iter().map(|p| p[0]).fold(f64::NEG_INFINITY, f64::max);
    close(min_x, 0.0);
    close(max_x, 62.0);

    let max_y = points.iter().map(|p| p[1].abs()).fold(0.0, f64::max);
    assert!((max_y * 2.0 - 17.7).abs() < 0.15);
}


#[test]
fn ek75_down_tube_axis_raises_only_the_dt_ht_junction_by_8mm() {
    let g = geometry_for(FrameSize::M);
    let reference = reference_skeleton(&g).unwrap();
    let dt = ek75_down_tube_axis(&g).unwrap();

    assert_eq!(dt.start, reference.bb_center);
    let dx = dt.end[0] - reference.head_tube_bottom[0];
    let dy = dt.end[1] - reference.head_tube_bottom[1];
    close((dx * dx + dy * dy).sqrt(), 8.0);

    let angle = g.head_tube_angle_deg.to_radians();
    close(dx, -8.0 * angle.cos());
    close(dy, 8.0 * angle.sin());
}
