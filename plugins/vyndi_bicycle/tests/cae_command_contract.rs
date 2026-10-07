use vyndi_bicycle::{execute_cae_command, CommandLevel};
use vyndi_geometry_engine::GEOMETRY_AUTHORITY_REV;

#[test]
fn cae_status_is_truthful_about_unqualified_inputs() {
    let reply = execute_cae_command("VY_CAE_STATUS", GEOMETRY_AUTHORITY_REV).unwrap();

    assert_eq!(reply.level, CommandLevel::Info);
    assert!(reply.message.contains("NOT_SOLVER_READY"));
    assert!(reply.message.contains("material=T700S:SUPPLIER_REFERENCE"));
    assert!(reply.message.contains("known=5"));
    assert!(reply.message.contains("missing=4"));
    assert!(reply.message.contains("laminate=UNDEFINED"));
    assert!(reply.message.contains("mesh=UNDEFINED"));
}

#[test]
fn fea_cases_are_registered_but_numeric_authority_is_pending() {
    let reply = execute_cae_command("VY_FEA_CASES", GEOMETRY_AUTHORITY_REV).unwrap();

    assert_eq!(reply.level, CommandLevel::Output);
    assert!(reply.message.contains("FEA-BB-TORSION"));
    assert!(reply.message.contains("FEA-HT-BRAKE"));
    assert!(reply.message.contains("PENDING_AUTHORITY"));
}

#[test]
fn cae_validation_lists_solver_blockers() {
    let reply = execute_cae_command("VY_CAE_VALIDATE", GEOMETRY_AUTHORITY_REV).unwrap();

    assert_eq!(reply.level, CommandLevel::Info);
    assert!(reply.message.contains("NOT_SOLVER_READY"));
    assert!(reply.message.contains("material"));
    assert!(reply.message.contains("laminate"));
    assert!(reply.message.contains("mesh"));
    assert!(reply.message.contains("load"));
    assert!(reply.message.contains("boundary"));
}

#[test]
fn failure_criteria_are_explicit_and_solver_neutral() {
    let reply = execute_cae_command("VY_FAILURE_CRITERIA", GEOMETRY_AUTHORITY_REV).unwrap();

    assert_eq!(reply.level, CommandLevel::Output);
    assert!(reply.message.contains("Tsai-Wu"));
    assert!(reply.message.contains("Hashin"));
    assert!(reply.message.contains("Max Stress"));
}

#[test]
fn unrelated_commands_are_not_claimed_by_cae_router() {
    assert!(execute_cae_command("LINE", GEOMETRY_AUTHORITY_REV).is_none());
}


#[test]
fn cae_pipeline_exposes_every_governed_gate_in_order() {
    let reply = execute_cae_command("VY_CAE_PIPELINE", GEOMETRY_AUTHORITY_REV).unwrap();

    assert_eq!(reply.level, CommandLevel::Output);
    assert!(reply.message.contains("GEOMETRY"));
    assert!(reply.message.contains("MATERIAL"));
    assert!(reply.message.contains("LAMINATE"));
    assert!(reply.message.contains("MESH"));
    assert!(reply.message.contains("LOAD_BC"));
    assert!(reply.message.contains("SOLVER"));
    assert!(reply.message.contains("FAILURE"));
    assert!(reply.message.contains("EVIDENCE"));
}


#[test]
fn material_status_reports_imported_toray_reference_cards_without_claiming_readiness() {
    let reply = execute_cae_command("VY_MATERIAL_STATUS", GEOMETRY_AUTHORITY_REV).unwrap();

    assert_eq!(reply.level, CommandLevel::Output);
    assert!(reply.message.contains("T700S"));
    assert!(reply.message.contains("T800H"));
    assert!(reply.message.contains("T300"));
    assert!(reply.message.contains("M40J"));
    assert!(reply.message.contains("SUPPLIER_REFERENCE"));
    assert!(reply.message.contains("NOT_SOLVER_READY"));
}
