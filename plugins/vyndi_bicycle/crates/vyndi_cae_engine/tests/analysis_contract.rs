use vyndi_cae_engine::{
    AnalysisCase, AnalysisRequest, BoundaryConditionStatus, FailureCriterion, LoadCaseKind,
    MeshDefinition, MeshKind, NumericDefinitionStatus, SolverReadiness,
};

#[test]
fn standard_case_names_exist_without_inventing_load_magnitudes() {
    let cases = AnalysisCase::standard_registry();

    assert!(cases.iter().any(|x| x.kind == LoadCaseKind::PedalingBbTorsion));
    assert!(cases.iter().any(|x| x.kind == LoadCaseKind::HeadTubeBraking));
    assert!(cases.iter().any(|x| x.kind == LoadCaseKind::SeatVertical));
    assert!(cases.iter().all(|x| x.loads == NumericDefinitionStatus::PendingAuthority));
    assert!(cases.iter().all(|x| x.boundary_conditions == BoundaryConditionStatus::PendingAuthority));
}

#[test]
fn solver_request_is_blocked_until_all_engineering_inputs_are_governed() {
    let request = AnalysisRequest::new("VEDM-301 Rev 5.3.9 Candidate E-K75", LoadCaseKind::HeadTubeBraking);
    let report = request.solver_readiness();

    assert_eq!(report.state, SolverReadiness::Blocked);
    assert!(report.missing.iter().any(|x| x.contains("material")));
    assert!(report.missing.iter().any(|x| x.contains("laminate")));
    assert!(report.missing.iter().any(|x| x.contains("mesh")));
    assert!(report.missing.iter().any(|x| x.contains("load")));
    assert!(report.missing.iter().any(|x| x.contains("boundary")));
}

#[test]
fn shell_mesh_definition_requires_positive_target_size() {
    assert!(MeshDefinition::new(MeshKind::Shell, 0.0).is_err());
    assert!(MeshDefinition::new(MeshKind::Shell, 4.0).is_ok());
}

#[test]
fn composite_failure_criteria_are_explicit() {
    let criteria = [
        FailureCriterion::TsaiWu,
        FailureCriterion::Hashin,
        FailureCriterion::MaxStress,
    ];
    assert_eq!(criteria.len(), 3);
}
