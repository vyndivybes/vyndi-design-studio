use vyndi_geometry_engine::{
    geometry_for, reference_skeleton, FrameSize, ReferenceKind,
};

fn close(a: f64, b: f64) {
    assert!((a - b).abs() < 1.0e-6, "{a} != {b}");
}

#[test]
fn medium_reference_skeleton_uses_only_available_authority() {
    let g = geometry_for(FrameSize::M);
    let s = reference_skeleton(&g).expect("valid M skeleton");

    close(s.bb_center[0], 0.0);
    close(s.bb_center[1], 0.0);
    close(s.head_tube_top[0], 388.0);
    close(s.head_tube_top[1], 555.0);
    close(s.head_tube_bottom[0], 425.0820393249937);
    close(s.head_tube_bottom[1], 440.87321804458156);
    close(s.rear_axle[0], -411.21648799628645);
    close(s.rear_axle[1], 75.0);

    assert_eq!(s.segments.len(), 7);
    assert!(s.segments.iter().any(|x| x.kind == ReferenceKind::Stack));
    assert!(s.segments.iter().any(|x| x.kind == ReferenceKind::Reach));
    assert!(s.segments.iter().any(|x| x.kind == ReferenceKind::HeadTube));
    assert!(s.segments.iter().any(|x| x.kind == ReferenceKind::SeatTubeAxis));
    assert!(s.segments.iter().any(|x| x.kind == ReferenceKind::EffectiveTopTube));
    assert!(s.segments.iter().any(|x| x.kind == ReferenceKind::Chainstay));
    assert!(s.segments.iter().any(|x| x.kind == ReferenceKind::BbDrop));
}

#[test]
fn reference_skeleton_has_no_front_axle_or_wheel_geometry() {
    let s = reference_skeleton(&geometry_for(FrameSize::M)).unwrap();

    assert!(s.front_axle.is_none());
    assert_eq!(s.wheel_radius_mm, Some(344.7));
}

#[test]
fn invalid_chainstay_bb_drop_combination_is_rejected() {
    let mut g = geometry_for(FrameSize::M);
    g.chainstay_mm = 50.0;
    g.bb_drop_mm = 75.0;

    let error = reference_skeleton(&g).unwrap_err();
    assert!(error.to_string().contains("chainstay"));
}
