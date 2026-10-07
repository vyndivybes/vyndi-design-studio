use vyndi_cae_engine::{
    AnalysisEvidence, AnalysisResult, ResultQualification, SolverIdentity,
};

#[test]
fn raw_result_is_not_release_evidence_without_provenance() {
    let result = AnalysisResult::new();
    assert_eq!(result.qualification(), ResultQualification::Unqualified);
}

#[test]
fn evidence_requires_geometry_material_mesh_case_and_solver_identity() {
    let evidence = AnalysisEvidence::default();
    let missing = evidence.missing_provenance();

    assert!(missing.iter().any(|x| x.contains("geometry")));
    assert!(missing.iter().any(|x| x.contains("material")));
    assert!(missing.iter().any(|x| x.contains("mesh")));
    assert!(missing.iter().any(|x| x.contains("case")));
    assert!(missing.iter().any(|x| x.contains("solver")));
}

#[test]
fn solver_identity_includes_name_version_and_input_hash() {
    let solver = SolverIdentity::new("solver-x", "1.2.3", "sha256:abc").unwrap();
    assert_eq!(solver.name, "solver-x");
    assert_eq!(solver.version, "1.2.3");
    assert_eq!(solver.input_hash, "sha256:abc");
}
