use vyndi_cae_engine::{
    toray_supplier_reference_cards, PropertyAuthority, SolverReadiness,
};

fn card<'a>(cards: &'a [vyndi_cae_engine::MaterialCard], designation: &str) -> &'a vyndi_cae_engine::MaterialCard {
    cards
        .iter()
        .find(|x| x.identity.designation == designation)
        .expect("supplier reference card")
}

#[test]
fn official_toray_reference_sheets_are_imported_without_promoting_them_to_spec_allowables() {
    let cards = toray_supplier_reference_cards();
    let t700s = card(&cards, "T700S");

    let e1 = t700s.get("E1").unwrap();
    assert_eq!(e1.value, 134_000.0);
    assert_eq!(e1.unit, "MPa");
    assert_eq!(e1.authority, PropertyAuthority::SupplierReference);

    assert_eq!(t700s.get("XT").unwrap().value, 2_860.0);
    assert_eq!(t700s.get("XC").unwrap().value, 1_450.0);
    assert_eq!(t700s.get("YT").unwrap().value, 81.0);
    assert_eq!(t700s.get("S12").unwrap().value, 136.0);

    let readiness = t700s.solver_readiness();
    assert_eq!(readiness.state, SolverReadiness::Blocked);
    assert!(readiness.reference_only.iter().any(|x| x == "E1"));
    assert!(readiness.missing.iter().any(|x| x.contains("E2")));
    assert!(readiness.missing.iter().any(|x| x.contains("G12")));
    assert!(readiness.missing.iter().any(|x| x.contains("NU12")));
    assert!(readiness.missing.iter().any(|x| x.contains("YC")));
}

#[test]
fn all_received_toray_sheets_have_distinct_traceable_reference_cards() {
    let cards = toray_supplier_reference_cards();
    assert_eq!(cards.len(), 4);

    assert_eq!(card(&cards, "T800H").get("E1").unwrap().value, 168_000.0);
    assert_eq!(card(&cards, "T300").get("XT").unwrap().value, 1_820.0);
    assert_eq!(card(&cards, "M40J").get("E1").unwrap().value, 226_000.0);

    for card in cards {
        assert!(!card.identity.revision.trim().is_empty());
        for property in card.properties().values() {
            assert!(property.source.is_some());
            assert_eq!(property.authority, PropertyAuthority::SupplierReference);
        }
    }
}
