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


#[test]
fn laminate_status_reports_m_size_seed_without_enabling_optional_k75_patches() {
    let reply = execute_cae_command("VY_LAMINATE_STATUS", GEOMETRY_AUTHORITY_REV).unwrap();

    assert_eq!(reply.level, CommandLevel::Output);
    assert!(reply.message.contains("M_DT"));
    assert!(reply.message.contains("7 plies"));
    assert!(reply.message.contains("1.578 mm"));
    assert!(reply.message.contains("DT-P6=PARTIAL_SPAN"));
    assert!(reply.message.contains("K75_R5_R6=INACTIVE"));
    assert!(reply.message.contains("DEVELOPMENT_ONLY"));
}

#[test]
fn mesh_status_exposes_open_convergence_and_hotspot_registry_without_inventing_size() {
    let reply = execute_cae_command("VY_MESH_STATUS", GEOMETRY_AUTHORITY_REV).unwrap();

    assert_eq!(reply.level, CommandLevel::Output);
    assert!(reply.message.contains("M_SHELL_FEA=OPEN"));
    assert!(reply.message.contains("CONVERGENCE=OPEN"));
    assert!(reply.message.contains("TARGET_SIZE=USER_GOVERNED"));
    assert!(reply.message.contains("HT_DT_SADDLE"));
    assert!(reply.message.contains("DT_BB_TRANSITION"));
}

#[test]
fn solver_status_reports_calculix_adapter_ready_but_run_blocked() {
    let reply = execute_cae_command("VY_SOLVER_STATUS", GEOMETRY_AUTHORITY_REV).unwrap();

    assert_eq!(reply.level, CommandLevel::Info);
    assert!(reply.message.contains("CalculiX"));
    assert!(reply.message.contains("ADAPTER_READY"));
    assert!(reply.message.contains("RUN_BLOCKED"));
    assert!(reply.message.contains("governed mesh"));
    assert!(reply.message.contains("loads"));
    assert!(reply.message.contains("boundary conditions"));
}
