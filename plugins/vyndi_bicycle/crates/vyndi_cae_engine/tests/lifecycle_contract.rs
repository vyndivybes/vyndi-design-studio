use vyndi_cae_engine::{
    AnalysisEvidence, AnalysisLifecycle, AnalysisLifecycleState, SolverIdentity,
};

fn complete_evidence() -> AnalysisEvidence {
    AnalysisEvidence {
        geometry_revision: Some("VEDM-301 Rev 5.3.9 Candidate E-K75".into()),
        material_revision: Some("MAT-01".into()),
        laminate_revision: Some("LAM-01".into()),
        mesh_hash: Some("sha256:mesh".into()),
        case_id: Some("FEA-HT-BRAKE".into()),
        solver: Some(SolverIdentity::new("solver-x", "1.0", "sha256:input").unwrap()),
        result_hash: Some("sha256:result".into()),
    }
}

#[test]
fn solver_completion_does_not_equal_validation() {
    let mut lifecycle = AnalysisLifecycle::default();
    lifecycle.mark_solved().unwrap();

    assert_eq!(lifecycle.state(), AnalysisLifecycleState::SolvedUnvalidated);
    assert!(lifecycle.release().is_err());
}

#[test]
fn validation_requires_complete_evidence() {
    let mut lifecycle = AnalysisLifecycle::default();
    lifecycle.mark_solved().unwrap();

    assert!(lifecycle.validate(&AnalysisEvidence::default()).is_err());
    assert_eq!(lifecycle.state(), AnalysisLifecycleState::SolvedUnvalidated);

    lifecycle.validate(&complete_evidence()).unwrap();
    assert_eq!(lifecycle.state(), AnalysisLifecycleState::Validated);
}

#[test]
fn release_requires_prior_validation() {
    let mut lifecycle = AnalysisLifecycle::default();
    lifecycle.mark_solved().unwrap();
    lifecycle.validate(&complete_evidence()).unwrap();
    lifecycle.release().unwrap();

    assert_eq!(lifecycle.state(), AnalysisLifecycleState::Released);
}
