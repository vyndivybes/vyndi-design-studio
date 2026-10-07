use vyndi_cae_engine::{
    ek75_m_down_tube_laminate, ek75_working_material_cards, PlyCoverage,
    PropertyAuthority, SolverReadiness,
};

fn card<'a>(
    cards: &'a [vyndi_cae_engine::MaterialCard],
    designation: &str,
) -> &'a vyndi_cae_engine::MaterialCard {
    cards
        .iter()
        .find(|x| x.identity.designation == designation)
        .expect("working material card")
}

#[test]
fn ek75_working_ud_cards_are_complete_for_development_but_not_release() {
    let cards = ek75_working_material_cards();
    let t700 = card(&cards, "UD-T700S");
    let t800 = card(&cards, "UD-T800S");

    assert_eq!(t700.get("E1").unwrap().value, 135_000.0);
    assert_eq!(t700.get("E2").unwrap().value, 8_500.0);
    assert_eq!(t700.get("G12").unwrap().value, 4_800.0);
    assert_eq!(t700.get("NU12").unwrap().value, 0.30);
    assert_eq!(t700.get("YT").unwrap().value, 60.0);
    assert_eq!(t700.get("YC").unwrap().value, 200.0);

    assert_eq!(t800.get("E1").unwrap().value, 145_000.0);
    assert_eq!(t800.get("E2").unwrap().value, 9_500.0);
    assert_eq!(t800.get("G12").unwrap().value, 5_200.0);

    assert_eq!(t700.solver_readiness().state, SolverReadiness::Blocked);
    assert_eq!(t700.development_solver_readiness().state, SolverReadiness::Ready);
    assert!(t700
        .properties()
        .values()
        .all(|p| p.authority == PropertyAuthority::Assumed));
}

#[test]
fn m_down_tube_seed_preserves_the_seven_ply_sequence() {
    let laminate = ek75_m_down_tube_laminate().unwrap();

    assert_eq!(laminate.plies.len(), 7);
    let angles: Vec<_> = laminate.plies.iter().map(|p| p.angle_deg).collect();
    assert_eq!(angles, vec![45.0, 0.0, 90.0, 0.0, -45.0, 0.0, 45.0]);

    let materials: Vec<_> = laminate
        .plies
        .iter()
        .map(|p| p.material_id.as_str())
        .collect();
    assert_eq!(
        materials,
        vec![
            "UD-T700S", "UD-T800S", "UD-T700S", "UD-T700S",
            "UD-T700S", "UD-T800S", "UD-T700S"
        ]
    );

    assert_eq!(laminate.plies[5].coverage, PlyCoverage::PartialSpan);
    assert!(laminate
        .plies
        .iter()
        .enumerate()
        .all(|(i, p)| i == 5 || p.coverage == PlyCoverage::FullWrap));

    assert!((laminate.total_thickness_mm() - 1.578).abs() < 1.0e-9);
    assert!((laminate.full_wrap_thickness_mm() - 1.349).abs() < 1.0e-9);
}

#[test]
fn k75_specific_optional_patches_are_not_silently_activated() {
    let laminate = ek75_m_down_tube_laminate().unwrap();
    assert!(laminate
        .plies
        .iter()
        .all(|p| !matches!(p.label.as_deref(), Some("DT-K75-R5" | "DT-K75-R6"))));
}
