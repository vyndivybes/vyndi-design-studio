use vyndi_geometry_engine::{
    frame_centerline_study, geometry_for, FrameMemberKind, FrameSize, GovernanceStatus,
};

fn close(a: f64, b: f64) {
    assert!((a - b).abs() < 1.0e-6, "{a} != {b}");
}

#[test]
fn medium_frame_study_builds_only_governed_centerlines() {
    let study = frame_centerline_study(&geometry_for(FrameSize::M)).unwrap();

    assert_eq!(study.members.len(), 5);
    assert!(study.members.iter().any(|m| m.kind == FrameMemberKind::SeatTubeAxis));
    assert!(study.members.iter().any(|m| m.kind == FrameMemberKind::TopTubeDatum));
    assert!(study.members.iter().any(|m| m.kind == FrameMemberKind::DownTube));
    assert!(study.members.iter().any(|m| m.kind == FrameMemberKind::HeadTube));
    assert!(study.members.iter().any(|m| m.kind == FrameMemberKind::Chainstay));

    assert!(study.seatstay.is_none());
    assert_eq!(study.seatstay_status, GovernanceStatus::PendingAuthority);
    assert!(study.front_axle.is_none());
}

#[test]
fn ett_and_sta_are_preserved_as_independent_authority_datums() {
    let study = frame_centerline_study(&geometry_for(FrameSize::M)).unwrap();

    close(study.ett_seat_point[0], -160.0);
    close(study.seat_axis_at_stack[0], -162.29335757305262);
    close(study.ett_sta_closure_residual_mm, 2.2933575730526172);
}

#[test]
fn xl_closure_residual_is_reported_not_silently_forced_closed() {
    let study = frame_centerline_study(&geometry_for(FrameSize::Xl)).unwrap();

    close(study.ett_sta_closure_residual_mm, 14.049870238113556);
    assert!(study.ett_sta_closure_residual_mm.abs() > 10.0);
}
