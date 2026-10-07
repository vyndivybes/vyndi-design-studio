use vyndi_cae_engine::{
    Laminate, MaterialCard, MaterialIdentity, PropertyAuthority, PropertyValue, Ply,
    SolverReadiness,
};

fn blank_t700s() -> MaterialCard {
    MaterialCard::new(MaterialIdentity {
        id: "TORAY_T700S_PROTOTYPE".into(),
        supplier: "Toray".into(),
        designation: "T700S".into(),
        revision: "UNFROZEN".into(),
    })
}

#[test]
fn identity_alone_never_makes_a_material_solver_ready() {
    let card = blank_t700s();
    let report = card.solver_readiness();

    assert_eq!(report.state, SolverReadiness::Blocked);
    assert!(report.missing.iter().any(|x| x.contains("E1")));
    assert!(report.missing.iter().any(|x| x.contains("Xt")));
}

#[test]
fn assumed_property_is_visible_and_blocks_release_grade_analysis() {
    let mut card = blank_t700s();
    card.set("E1", PropertyValue::new(120_000.0, "MPa", PropertyAuthority::Assumed))
        .unwrap();

    let report = card.solver_readiness();
    assert_eq!(report.state, SolverReadiness::Blocked);
    assert!(report.assumed.iter().any(|x| x == "E1"));
}

#[test]
fn laminate_rejects_invalid_ply_thickness() {
    let ply = Ply::new("TORAY_T700S_PROTOTYPE", -0.1, 0.0);
    assert!(ply.is_err());
}

#[test]
fn laminate_tracks_total_thickness_and_material_references() {
    let laminate = Laminate::new(vec![
        Ply::new("MAT-A", 0.224, 0.0).unwrap(),
        Ply::new("MAT-A", 0.224, 45.0).unwrap(),
        Ply::new("MAT-A", 0.224, -45.0).unwrap(),
    ])
    .unwrap();

    assert!((laminate.total_thickness_mm() - 0.672).abs() < 1.0e-9);
    assert_eq!(laminate.material_ids(), vec!["MAT-A".to_string()]);
}
