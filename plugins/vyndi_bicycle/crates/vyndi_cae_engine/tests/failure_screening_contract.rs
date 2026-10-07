use vyndi_cae_engine::{
    hashin_plane_stress, tsai_wu, tsai_wu_f12_bounds, FailureStressState,
    HashinMode, MaterialStrengths,
};

fn strengths() -> MaterialStrengths {
    MaterialStrengths {
        xt_mpa: 2400.0,
        xc_mpa: 1400.0,
        yt_mpa: 60.0,
        yc_mpa: 200.0,
        s12_mpa: 90.0,
    }
}

fn close(a: f64, b: f64) {
    assert!((a - b).abs() < 1.0e-9, "{a} != {b}");
}

#[test]
fn tsai_wu_hits_unity_at_uniaxial_tensile_allowable() {
    let result = tsai_wu(
        FailureStressState { sigma1_mpa: 2400.0, sigma2_mpa: 0.0, tau12_mpa: 0.0 },
        strengths(),
        0.0,
    )
    .unwrap();

    close(result.failure_index, 1.0);
    close(result.strength_ratio, 1.0);
}

#[test]
fn tsai_wu_hits_unity_at_uniaxial_compressive_allowable() {
    let result = tsai_wu(
        FailureStressState { sigma1_mpa: -1400.0, sigma2_mpa: 0.0, tau12_mpa: 0.0 },
        strengths(),
        0.0,
    )
    .unwrap();

    close(result.failure_index, 1.0);
    close(result.strength_ratio, 1.0);
}

#[test]
fn f12_sensitivity_bounds_include_zero_and_plus_minus_half_root_bound() {
    let bounds = tsai_wu_f12_bounds(strengths()).unwrap();

    close(bounds[1], 0.0);
    close(bounds[0], -bounds[2]);
    assert!(bounds[0] < 0.0);
    assert!(bounds[2] > 0.0);
}

#[test]
fn hashin_identifies_fibre_tension_at_xt() {
    let result = hashin_plane_stress(
        FailureStressState { sigma1_mpa: 2400.0, sigma2_mpa: 0.0, tau12_mpa: 0.0 },
        strengths(),
    )
    .unwrap();

    close(result.fibre_tension, 1.0);
    assert_eq!(result.governing_mode, HashinMode::FibreTension);
}

#[test]
fn zero_stress_has_zero_failure_index_and_infinite_strength_ratio() {
    let result = tsai_wu(
        FailureStressState { sigma1_mpa: 0.0, sigma2_mpa: 0.0, tau12_mpa: 0.0 },
        strengths(),
        0.0,
    )
    .unwrap();

    close(result.failure_index, 0.0);
    assert!(result.strength_ratio.is_infinite());
}
