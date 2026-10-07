use vyndi_cae_engine::{
    CalculixAdapter, CalculixCase, CalculixCompositePly, CalculixConstraint, CalculixLoad,
    CalculixOrthotropicMaterial, SolverBackendKind, SolverRunRequest,
};

fn governed_case() -> CalculixCase {
    CalculixCase {
        case_id: "FEA-HT-BRAKE".into(),
        heading: "VYNDI E-K75 governed composite shell case".into(),
        nodes: vec![
            (1, [0.0, 0.0, 0.0]),
            (2, [10.0, 0.0, 0.0]),
            (3, [10.0, 10.0, 0.0]),
            (4, [0.0, 10.0, 0.0]),
            (5, [5.0, 0.0, 0.0]),
            (6, [10.0, 5.0, 0.0]),
            (7, [5.0, 10.0, 0.0]),
            (8, [0.0, 5.0, 0.0]),
        ],
        shell_elements: vec![(1, [1, 2, 3, 4, 5, 6, 7, 8])],
        materials: vec![CalculixOrthotropicMaterial {
            name: "TEST_UD".into(),
            e1_mpa: 135_000.0,
            e2_mpa: 8_500.0,
            e3_mpa: 8_500.0,
            nu12: 0.30,
            nu13: 0.30,
            nu23: 0.45,
            g12_mpa: 4_800.0,
            g13_mpa: 4_800.0,
            g23_mpa: 3_400.0,
        }],
        composite_plies: vec![
            CalculixCompositePly {
                thickness_mm: 0.224,
                material_name: "TEST_UD".into(),
                orientation_deg: 45.0,
            },
            CalculixCompositePly {
                thickness_mm: 0.224,
                material_name: "TEST_UD".into(),
                orientation_deg: -45.0,
            },
        ],
        constraints: vec![CalculixConstraint {
            node_set: "FIXED".into(),
            nodes: vec![1, 4, 8],
            first_dof: 1,
            last_dof: 6,
            value: 0.0,
        }],
        loads: vec![CalculixLoad {
            node_set: "LOAD".into(),
            nodes: vec![2, 3, 6],
            dof: 1,
            magnitude: 100.0,
        }],
    }
}

#[test]
fn calculix_adapter_emits_deterministic_composite_shell_deck_when_inputs_are_complete() {
    let adapter = CalculixAdapter;
    let case = governed_case();
    let request = SolverRunRequest {
        case_id: case.case_id.clone(),
        working_directory: "analysis/fea-ht-brake".into(),
    };

    let deck = adapter.prepare_case(&request, &case).unwrap();

    assert_eq!(deck.backend, SolverBackendKind::Calculix);
    assert_eq!(deck.input_name, "FEA-HT-BRAKE.inp");
    assert!(deck.input_text.contains("*NODE"));
    assert!(deck.input_text.contains("*ELEMENT, TYPE=S8R, ELSET=FRAME"));
    assert!(deck.input_text.contains("*ELASTIC, TYPE=ENGINEERING CONSTANTS"));
    assert!(deck.input_text.contains("*ORIENTATION, NAME=PLY_OR_001"));
    assert!(deck.input_text.contains("3, 45.000000000"));
    assert!(deck.input_text.contains("*SHELL SECTION, ELSET=FRAME, COMPOSITE"));
    assert!(deck.input_text.contains("0.224000000, , TEST_UD, PLY_OR_001"));
    assert!(deck.input_text.contains("*NSET, NSET=FIXED"));
    assert!(deck.input_text.contains("*NSET, NSET=LOAD"));
    assert!(deck.input_text.contains("*BOUNDARY"));
    assert!(deck.input_text.contains("*CLOAD"));
    assert!(deck.input_text.contains("*STATIC"));
    assert!(deck.input_hash.starts_with("fnv1a64:"));
}

#[test]
fn calculix_case_refuses_missing_constraints_loads_or_composite_plies() {
    let adapter = CalculixAdapter;
    let request = SolverRunRequest {
        case_id: "X".into(),
        working_directory: "analysis/x".into(),
    };

    let mut case = governed_case();
    case.constraints.clear();
    assert!(adapter.prepare_case(&request, &case).is_err());

    let mut case = governed_case();
    case.loads.clear();
    assert!(adapter.prepare_case(&request, &case).is_err());

    let mut case = governed_case();
    case.composite_plies.clear();
    assert!(adapter.prepare_case(&request, &case).is_err());
}
