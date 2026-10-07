use vyndi_cae_engine::{
    ek75_hotspot_registry, MeshConvergencePlan, MeshKind, MeshRegionKind,
};

#[test]
fn convergence_plan_refines_monotonically_from_user_supplied_base_size() {
    let plan = MeshConvergencePlan::new(MeshKind::Shell, 8.0).unwrap();

    assert_eq!(plan.levels.len(), 3);
    assert_eq!(plan.levels[0].target_size_mm, 8.0);
    assert_eq!(plan.levels[1].target_size_mm, 6.0);
    assert_eq!(plan.levels[2].target_size_mm, 4.0);
    assert!(plan.levels.windows(2).all(|w| w[1].target_size_mm < w[0].target_size_mm));
    assert!(!plan.qualified);
}

#[test]
fn convergence_plan_rejects_nonpositive_base_size() {
    assert!(MeshConvergencePlan::new(MeshKind::Shell, 0.0).is_err());
    assert!(MeshConvergencePlan::new(MeshKind::Shell, -1.0).is_err());
}

#[test]
fn ek75_hotspots_cover_the_controlled_structural_interrogation_regions() {
    let hotspots = ek75_hotspot_registry();

    for id in [
        "HT_LOWER_BEARING_TO_DT",
        "HT_DT_SADDLE",
        "K75_FORWARD_WALL",
        "K75_TRAILING_CORNERS",
        "DT_WHEEL_RELIEF",
        "DT_BB_TRANSITION",
        "BEARING_OVALISATION",
    ] {
        assert!(hotspots.iter().any(|h| h.id == id));
    }

    assert!(hotspots
        .iter()
        .all(|h| h.kind == MeshRegionKind::LocalRefinement));
    assert!(hotspots.iter().all(|h| h.target_size_mm.is_none()));
}
