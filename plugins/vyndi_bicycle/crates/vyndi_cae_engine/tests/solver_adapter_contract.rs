use vyndi_cae_engine::{
    SolverAdapter, SolverBackendKind, SolverDeck, SolverRunRequest, SolverRunStatus,
};

struct FakeAdapter;

impl SolverAdapter for FakeAdapter {
    fn backend(&self) -> SolverBackendKind {
        SolverBackendKind::Custom
    }

    fn prepare(&self, request: &SolverRunRequest) -> Result<SolverDeck, String> {
        Ok(SolverDeck {
            backend: self.backend(),
            input_name: "case.inp".into(),
            input_text: format!("CASE={}", request.case_id),
            input_hash: "sha256:test".into(),
        })
    }

    fn run(&self, _deck: &SolverDeck) -> Result<SolverRunStatus, String> {
        Ok(SolverRunStatus::Completed)
    }
}

#[test]
fn solver_adapter_is_replaceable_and_external_to_cad_core() {
    let adapter = FakeAdapter;
    let request = SolverRunRequest {
        case_id: "FEA-HT-BRAKE".into(),
        working_directory: "analysis/fea-ht-brake".into(),
    };

    let deck = adapter.prepare(&request).unwrap();
    assert_eq!(deck.backend, SolverBackendKind::Custom);
    assert_eq!(adapter.run(&deck).unwrap(), SolverRunStatus::Completed);
}

#[test]
fn solver_deck_requires_nonempty_hash_and_input() {
    assert!(SolverDeck::validated(
        SolverBackendKind::Calculix,
        "case.inp",
        "",
        "sha256:test"
    )
    .is_err());

    assert!(SolverDeck::validated(
        SolverBackendKind::Calculix,
        "case.inp",
        "*HEADING",
        ""
    )
    .is_err());
}
