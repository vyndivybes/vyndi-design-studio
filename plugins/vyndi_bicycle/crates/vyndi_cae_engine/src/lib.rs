//! Solver-neutral governed CAE contracts for VYNDI bicycle engineering.
//!
//! The crate deliberately does not run a solver. It defines the engineering
//! inputs, readiness gates, composite failure criteria and provenance required
//! before an external solver adapter may execute.

use std::collections::{BTreeMap, BTreeSet};
use std::fmt;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PropertyAuthority {
    /// Supplier-controlled specification/allowable data suitable for the
    /// intended analysis context.
    Supplier,
    /// Supplier-published reference/typical data explicitly not promoted to a
    /// design allowable or specification value.
    SupplierReference,
    Derived,
    Assumed,
    Validated,
}

#[derive(Debug, Clone, PartialEq)]
pub struct SourceReference {
    pub document: String,
    pub revision: String,
    pub method: String,
    pub note: String,
}

#[derive(Debug, Clone, PartialEq)]
pub struct PropertyValue {
    pub value: f64,
    pub unit: String,
    pub authority: PropertyAuthority,
    pub source: Option<SourceReference>,
}

impl PropertyValue {
    pub fn new(value: f64, unit: impl Into<String>, authority: PropertyAuthority) -> Self {
        Self {
            value,
            unit: unit.into(),
            authority,
            source: None,
        }
    }

    pub fn with_source(mut self, source: SourceReference) -> Self {
        self.source = Some(source);
        self
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MaterialIdentity {
    pub id: String,
    pub supplier: String,
    pub designation: String,
    pub revision: String,
}

#[derive(Debug, Clone, PartialEq)]
pub struct MaterialCard {
    pub identity: MaterialIdentity,
    properties: BTreeMap<String, PropertyValue>,
}

impl MaterialCard {
    pub fn new(identity: MaterialIdentity) -> Self {
        Self {
            identity,
            properties: BTreeMap::new(),
        }
    }

    pub fn set(&mut self, name: impl Into<String>, property: PropertyValue) -> Result<(), CaeError> {
        let name = name.into();
        let key = canonical_property_name(&name)?;
        if !property.value.is_finite() {
            return Err(CaeError::InvalidProperty(format!("{key} must be finite")));
        }
        if property.unit.trim().is_empty() {
            return Err(CaeError::InvalidProperty(format!("{key} requires a unit")));
        }
        self.properties.insert(key, property);
        Ok(())
    }

    pub fn get(&self, name: &str) -> Option<&PropertyValue> {
        canonical_property_name(name)
            .ok()
            .and_then(|key| self.properties.get(&key))
    }

    pub fn solver_readiness(&self) -> ReadinessReport {
        const REQUIRED: &[&str] = &[
            "E1", "E2", "G12", "NU12", "XT", "XC", "YT", "YC", "S12",
        ];

        let mut missing = Vec::new();
        let mut assumed = Vec::new();
        let mut reference_only = Vec::new();
        for key in REQUIRED {
            match self.properties.get(*key) {
                None => missing.push(format!("{key} material property missing")),
                Some(value) if value.authority == PropertyAuthority::Assumed => {
                    assumed.push((*key).to_string())
                }
                Some(value) if value.authority == PropertyAuthority::SupplierReference => {
                    reference_only.push((*key).to_string())
                }
                Some(_) => {}
            }
        }

        ReadinessReport {
            state: if missing.is_empty() && assumed.is_empty() && reference_only.is_empty() {
                SolverReadiness::Ready
            } else {
                SolverReadiness::Blocked
            },
            missing,
            assumed,
            reference_only,
        }
    }

    /// Development studies may proceed with fully populated working/assumed
    /// cards, but the warnings remain visible and release readiness stays blocked.
    pub fn development_solver_readiness(&self) -> ReadinessReport {
        let release = self.solver_readiness();
        ReadinessReport {
            state: if release.missing.is_empty() {
                SolverReadiness::Ready
            } else {
                SolverReadiness::Blocked
            },
            missing: release.missing,
            assumed: release.assumed,
            reference_only: release.reference_only,
        }
    }

    pub fn properties(&self) -> &BTreeMap<String, PropertyValue> {
        &self.properties
    }
}

fn canonical_property_name(name: &str) -> Result<String, CaeError> {
    let key = name.trim().to_ascii_uppercase();
    match key.as_str() {
        "E1" | "E2" | "G12" | "NU12" | "XT" | "XC" | "YT" | "YC" | "S12"
        | "DENSITY" => Ok(key),
        _ => Err(CaeError::InvalidProperty(format!(
            "unsupported material property '{name}'"
        ))),
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SolverReadiness {
    Ready,
    Blocked,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ReadinessReport {
    pub state: SolverReadiness,
    pub missing: Vec<String>,
    pub assumed: Vec<String>,
    pub reference_only: Vec<String>,
}


pub fn toray_supplier_reference_cards() -> Vec<MaterialCard> {
    vec![
        supplier_reference_card(
            "TORAY_T700S_TDS_2025",
            "T700S",
            "TORAYCA T700S Rev. 11/24/2025",
            "T700S-Data-Sheet.pdf",
            134_000.0,
            2_860.0,
            1_450.0,
            81.0,
            136.0,
            "Composite properties normalized to 60% fiber volume; cured with epoxy at 130 C. Supplier states data are reference-only and not intended for specification purposes.",
        ),
        supplier_reference_card(
            "TORAY_T800H_TDS_2018",
            "T800H",
            "T800H Rev. 1 / 2018-04-13",
            "T800H-Technical-Data-Sheet-1 (1).pdf",
            168_000.0,
            2_920.0,
            1_550.0,
            97.0,
            164.0,
            "Composite properties normalized to 60% fiber volume; cured with #2592 epoxy at 130 C. Supplier states data are reference-only and not intended for specification purposes.",
        ),
        supplier_reference_card(
            "TORAY_T300_TDS_2025",
            "T300",
            "T300 Rev. 2025-04-22",
            "T300-Technical-Data-Sheet-1 (2).pdf",
            140_000.0,
            1_820.0,
            1_470.0,
            76.0,
            95.0,
            "Composite properties normalized to 60% fiber volume; cured with #2500 epoxy at 130 C. Supplier states data are reference-only and not intended for specification purposes.",
        ),
        supplier_reference_card(
            "TORAY_M40J_TDS_2018",
            "M40J",
            "M40J Rev. 1 / 2018-04-13",
            "M40J-Technical-Data-Sheet-1.pdf",
            226_000.0,
            2_500.0,
            1_270.0,
            63.0,
            123.0,
            "Composite properties normalized to 60% fiber volume; cured with #2592 epoxy at 130 C. Supplier states data are reference-only and not intended for specification purposes.",
        ),
    ]
}

fn supplier_reference_card(
    id: &str,
    designation: &str,
    revision: &str,
    document: &str,
    e1_mpa: f64,
    xt_mpa: f64,
    xc_mpa: f64,
    yt_mpa: f64,
    s12_mpa: f64,
    note: &str,
) -> MaterialCard {
    let mut card = MaterialCard::new(MaterialIdentity {
        id: id.into(),
        supplier: "Toray".into(),
        designation: designation.into(),
        revision: revision.into(),
    });

    let mut add = |name: &str, value: f64, method: &str| {
        card.set(
            name,
            PropertyValue::new(value, "MPa", PropertyAuthority::SupplierReference).with_source(
                SourceReference {
                    document: document.into(),
                    revision: revision.into(),
                    method: method.into(),
                    note: note.into(),
                },
            ),
        )
        .expect("hard-coded supplier reference property is valid");
    };

    add("E1", e1_mpa, "ASTM D3039 tensile modulus");
    add("XT", xt_mpa, "ASTM D3039 tensile strength");
    add("XC", xc_mpa, "SACMA SRM 1R-94 compressive strength");
    add("YT", yt_mpa, "ASTM D3039 90-degree tensile strength");
    add("S12", s12_mpa, "ASTM D3518 in-plane shear strength");
    card
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PlyCoverage {
    FullWrap,
    PartialSpan,
    Patch,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Ply {
    pub material_id: String,
    pub thickness_mm: f64,
    pub angle_deg: f64,
    pub label: Option<String>,
    pub coverage: PlyCoverage,
}

impl Ply {
    pub fn new(
        material_id: impl Into<String>,
        thickness_mm: f64,
        angle_deg: f64,
    ) -> Result<Self, CaeError> {
        let material_id = material_id.into();
        if material_id.trim().is_empty() {
            return Err(CaeError::InvalidLaminate(
                "ply material id cannot be empty".into(),
            ));
        }
        if !thickness_mm.is_finite() || thickness_mm <= 0.0 {
            return Err(CaeError::InvalidLaminate(
                "ply thickness must be finite and greater than zero".into(),
            ));
        }
        if !angle_deg.is_finite() {
            return Err(CaeError::InvalidLaminate(
                "ply angle must be finite".into(),
            ));
        }
        Ok(Self {
            material_id,
            thickness_mm,
            angle_deg,
            label: None,
            coverage: PlyCoverage::FullWrap,
        })
    }

    pub fn named(mut self, label: impl Into<String>) -> Self {
        self.label = Some(label.into());
        self
    }

    pub fn with_coverage(mut self, coverage: PlyCoverage) -> Self {
        self.coverage = coverage;
        self
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct Laminate {
    pub plies: Vec<Ply>,
}

impl Laminate {
    pub fn new(plies: Vec<Ply>) -> Result<Self, CaeError> {
        if plies.is_empty() {
            return Err(CaeError::InvalidLaminate(
                "laminate requires at least one ply".into(),
            ));
        }
        Ok(Self { plies })
    }

    pub fn total_thickness_mm(&self) -> f64 {
        self.plies.iter().map(|p| p.thickness_mm).sum()
    }

    pub fn material_ids(&self) -> Vec<String> {
        self.plies
            .iter()
            .map(|p| p.material_id.clone())
            .collect::<BTreeSet<_>>()
            .into_iter()
            .collect()
    }

    pub fn full_wrap_thickness_mm(&self) -> f64 {
        self.plies
            .iter()
            .filter(|p| p.coverage == PlyCoverage::FullWrap)
            .map(|p| p.thickness_mm)
            .sum()
    }
}


pub fn ek75_working_material_cards() -> Vec<MaterialCard> {
    vec![
        working_ud_card(
            "WORKING_UD_T700S",
            "UD-T700S",
            135_000.0,
            8_500.0,
            4_800.0,
            0.30,
            2_400.0,
            1_400.0,
            60.0,
            200.0,
            90.0,
        ),
        working_ud_card(
            "WORKING_UD_T800S",
            "UD-T800S",
            145_000.0,
            9_500.0,
            5_200.0,
            0.30,
            2_500.0,
            1_500.0,
            60.0,
            200.0,
            90.0,
        ),
    ]
}

fn working_ud_card(
    id: &str,
    designation: &str,
    e1: f64,
    e2: f64,
    g12: f64,
    nu12: f64,
    xt: f64,
    xc: f64,
    yt: f64,
    yc: f64,
    s12: f64,
) -> MaterialCard {
    let revision = "VEDM-301 Rev 5.3.9 Candidate E-K75 working basis";
    let source = |method: &str| SourceReference {
        document: "VEDM-301 Rev 5.3.9 Candidate E-K75 Development Dossier Rev 0.1".into(),
        revision: revision.into(),
        method: method.into(),
        note: "Working engineering definition for controlled development only; not supplier-qualified release allowables.".into(),
    };
    let mut card = MaterialCard::new(MaterialIdentity {
        id: id.into(),
        supplier: "VYNDI working engineering basis".into(),
        designation: designation.into(),
        revision: revision.into(),
    });

    for (name, value, unit) in [
        ("E1", e1, "MPa"),
        ("E2", e2, "MPa"),
        ("G12", g12, "MPa"),
        ("NU12", nu12, "1"),
        ("XT", xt, "MPa"),
        ("XC", xc, "MPa"),
        ("YT", yt, "MPa"),
        ("YC", yc, "MPa"),
        ("S12", s12, "MPa"),
    ] {
        card.set(
            name,
            PropertyValue::new(value, unit, PropertyAuthority::Assumed)
                .with_source(source("controlled working material basis")),
        )
        .expect("hard-coded working property is valid");
    }
    card
}

pub fn ek75_m_down_tube_laminate() -> Result<Laminate, CaeError> {
    let t700 = 0.224;
    let t800 = 0.229;
    Laminate::new(vec![
        Ply::new("UD-T700S", t700, 45.0)?.named("DT-P1"),
        Ply::new("UD-T800S", t800, 0.0)?.named("DT-P2"),
        Ply::new("UD-T700S", t700, 90.0)?.named("DT-P3"),
        Ply::new("UD-T700S", t700, 0.0)?.named("DT-P4"),
        Ply::new("UD-T700S", t700, -45.0)?.named("DT-P5"),
        Ply::new("UD-T800S", t800, 0.0)?
            .named("DT-P6")
            .with_coverage(PlyCoverage::PartialSpan),
        Ply::new("UD-T700S", t700, 45.0)?.named("DT-P7"),
    ])
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LoadCaseKind {
    PedalingBbTorsion,
    HeadTubeBraking,
    SeatVertical,
    DropoutLateral,
    LateralStiffness,
    VerticalCompliance,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NumericDefinitionStatus {
    PendingAuthority,
    Governed,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BoundaryConditionStatus {
    PendingAuthority,
    Governed,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AnalysisCase {
    pub id: &'static str,
    pub kind: LoadCaseKind,
    pub loads: NumericDefinitionStatus,
    pub boundary_conditions: BoundaryConditionStatus,
}

impl AnalysisCase {
    pub fn standard_registry() -> Vec<Self> {
        vec![
            Self::pending("FEA-BB-TORSION", LoadCaseKind::PedalingBbTorsion),
            Self::pending("FEA-HT-BRAKE", LoadCaseKind::HeadTubeBraking),
            Self::pending("FEA-SEAT-VERT", LoadCaseKind::SeatVertical),
            Self::pending("FEA-DROPOUT-LAT", LoadCaseKind::DropoutLateral),
            Self::pending("FEA-LAT-STIFF", LoadCaseKind::LateralStiffness),
            Self::pending("FEA-VERT-COMP", LoadCaseKind::VerticalCompliance),
        ]
    }

    fn pending(id: &'static str, kind: LoadCaseKind) -> Self {
        Self {
            id,
            kind,
            loads: NumericDefinitionStatus::PendingAuthority,
            boundary_conditions: BoundaryConditionStatus::PendingAuthority,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MeshKind {
    Shell,
    Solid,
    Mixed,
}

#[derive(Debug, Clone, PartialEq)]
pub struct MeshDefinition {
    pub kind: MeshKind,
    pub target_size_mm: f64,
    pub mesh_hash: Option<String>,
    pub convergence_qualified: bool,
}

impl MeshDefinition {
    pub fn new(kind: MeshKind, target_size_mm: f64) -> Result<Self, CaeError> {
        if !target_size_mm.is_finite() || target_size_mm <= 0.0 {
            return Err(CaeError::InvalidMesh(
                "target mesh size must be finite and greater than zero".into(),
            ));
        }
        Ok(Self {
            kind,
            target_size_mm,
            mesh_hash: None,
            convergence_qualified: false,
        })
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct MeshConvergencePlan {
    pub kind: MeshKind,
    pub levels: Vec<MeshDefinition>,
    pub qualified: bool,
}

impl MeshConvergencePlan {
    pub fn new(kind: MeshKind, base_target_size_mm: f64) -> Result<Self, CaeError> {
        if !base_target_size_mm.is_finite() || base_target_size_mm <= 0.0 {
            return Err(CaeError::InvalidMesh(
                "base mesh target size must be finite and greater than zero".into(),
            ));
        }
        Ok(Self {
            kind,
            levels: vec![
                MeshDefinition::new(kind, base_target_size_mm)?,
                MeshDefinition::new(kind, base_target_size_mm * 0.75)?,
                MeshDefinition::new(kind, base_target_size_mm * 0.50)?,
            ],
            qualified: false,
        })
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MeshRegionKind {
    LocalRefinement,
}

#[derive(Debug, Clone, PartialEq)]
pub struct MeshRegion {
    pub id: &'static str,
    pub description: &'static str,
    pub kind: MeshRegionKind,
    pub target_size_mm: Option<f64>,
}

pub fn ek75_hotspot_registry() -> Vec<MeshRegion> {
    [
        ("HT_LOWER_BEARING_TO_DT", "Lower HT between IS52 bearing region and raised DT load introduction"),
        ("HT_DT_SADDLE", "HT/DT saddle and curvature-transition zone"),
        ("K75_FORWARD_WALL", "Forward K75 wall at closest front-wheel approach"),
        ("K75_TRAILING_CORNERS", "Kamm truncation corners and rear flat face"),
        ("DT_WHEEL_RELIEF", "DT free span s=0.15..0.35 wheel-relief region"),
        ("DT_BB_TRANSITION", "DT/BB transition and local continuity reinforcement"),
        ("BEARING_OVALISATION", "Bearing-seat ovalisation and steering-torsion transfer"),
    ]
    .into_iter()
    .map(|(id, description)| MeshRegion {
        id,
        description,
        kind: MeshRegionKind::LocalRefinement,
        target_size_mm: None,
    })
    .collect()
}
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct MaterialStrengths {
    pub xt_mpa: f64,
    pub xc_mpa: f64,
    pub yt_mpa: f64,
    pub yc_mpa: f64,
    pub s12_mpa: f64,
}

impl MaterialStrengths {
    fn validate(self) -> Result<Self, CaeError> {
        for (name, value) in [
            ("Xt", self.xt_mpa),
            ("Xc", self.xc_mpa),
            ("Yt", self.yt_mpa),
            ("Yc", self.yc_mpa),
            ("S12", self.s12_mpa),
        ] {
            if !value.is_finite() || value <= 0.0 {
                return Err(CaeError::InvalidFailureInput(format!(
                    "{name} must be finite and greater than zero"
                )));
            }
        }
        Ok(self)
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct FailureStressState {
    pub sigma1_mpa: f64,
    pub sigma2_mpa: f64,
    pub tau12_mpa: f64,
}

impl FailureStressState {
    fn validate(self) -> Result<Self, CaeError> {
        if [self.sigma1_mpa, self.sigma2_mpa, self.tau12_mpa]
            .iter()
            .all(|v| v.is_finite())
        {
            Ok(self)
        } else {
            Err(CaeError::InvalidFailureInput(
                "stress state must contain only finite values".into(),
            ))
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct TsaiWuResult {
    pub failure_index: f64,
    pub strength_ratio: f64,
    pub f12: f64,
}

pub fn tsai_wu_f12_bounds(strengths: MaterialStrengths) -> Result<[f64; 3], CaeError> {
    let s = strengths.validate()?;
    let f11 = 1.0 / (s.xt_mpa * s.xc_mpa);
    let f22 = 1.0 / (s.yt_mpa * s.yc_mpa);
    let bound = 0.5 * (f11 * f22).sqrt();
    Ok([-bound, 0.0, bound])
}

/// Signed plane-stress Tsai-Wu screening with the positive strength-ratio root.
/// The strength ratio solves a*R^2 + b*R - 1 = 0 and is not approximated by 1/FI.
pub fn tsai_wu(
    stress: FailureStressState,
    strengths: MaterialStrengths,
    f12: f64,
) -> Result<TsaiWuResult, CaeError> {
    let s = strengths.validate()?;
    let q = stress.validate()?;
    if !f12.is_finite() {
        return Err(CaeError::InvalidFailureInput("F12 must be finite".into()));
    }

    let f1 = 1.0 / s.xt_mpa - 1.0 / s.xc_mpa;
    let f2 = 1.0 / s.yt_mpa - 1.0 / s.yc_mpa;
    let f11 = 1.0 / (s.xt_mpa * s.xc_mpa);
    let f22 = 1.0 / (s.yt_mpa * s.yc_mpa);
    let f66 = 1.0 / (s.s12_mpa * s.s12_mpa);

    let a = f11 * q.sigma1_mpa.powi(2)
        + f22 * q.sigma2_mpa.powi(2)
        + 2.0 * f12 * q.sigma1_mpa * q.sigma2_mpa
        + f66 * q.tau12_mpa.powi(2);
    let b = f1 * q.sigma1_mpa + f2 * q.sigma2_mpa;
    let fi = a + b;

    let strength_ratio = if a.abs() <= 1.0e-18 {
        if b.abs() <= 1.0e-18 {
            f64::INFINITY
        } else {
            let r = 1.0 / b;
            if r > 0.0 {
                r
            } else {
                return Err(CaeError::InvalidFailureInput(
                    "Tsai-Wu strength-ratio equation has no positive root".into(),
                ));
            }
        }
    } else {
        let discriminant = b * b + 4.0 * a;
        if discriminant < 0.0 {
            return Err(CaeError::InvalidFailureInput(
                "Tsai-Wu strength-ratio discriminant is negative".into(),
            ));
        }
        let sqrt_d = discriminant.sqrt();
        let r1 = (-b + sqrt_d) / (2.0 * a);
        let r2 = (-b - sqrt_d) / (2.0 * a);
        [r1, r2]
            .into_iter()
            .filter(|r| r.is_finite() && *r > 0.0)
            .fold(f64::INFINITY, f64::min)
    };

    if !strength_ratio.is_finite() && !(a.abs() <= 1.0e-18 && b.abs() <= 1.0e-18) {
        return Err(CaeError::InvalidFailureInput(
            "Tsai-Wu strength-ratio equation has no positive finite root".into(),
        ));
    }

    Ok(TsaiWuResult { failure_index: fi, strength_ratio, f12 })
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HashinMode {
    FibreTension,
    FibreCompression,
    MatrixTension,
    MatrixCompression,
    None,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct HashinResult {
    pub fibre_tension: f64,
    pub fibre_compression: f64,
    pub matrix_tension: f64,
    pub matrix_compression: f64,
    pub governing_mode: HashinMode,
    pub governing_index: f64,
}

/// Plane-stress Hashin initiation screening for sigma1, sigma2 and tau12.
pub fn hashin_plane_stress(
    stress: FailureStressState,
    strengths: MaterialStrengths,
) -> Result<HashinResult, CaeError> {
    let s = strengths.validate()?;
    let q = stress.validate()?;

    let fibre_tension = if q.sigma1_mpa >= 0.0 {
        (q.sigma1_mpa / s.xt_mpa).powi(2) + (q.tau12_mpa / s.s12_mpa).powi(2)
    } else { 0.0 };
    let fibre_compression = if q.sigma1_mpa < 0.0 {
        (q.sigma1_mpa / s.xc_mpa).powi(2)
    } else { 0.0 };
    let matrix_tension = if q.sigma2_mpa >= 0.0 {
        (q.sigma2_mpa / s.yt_mpa).powi(2) + (q.tau12_mpa / s.s12_mpa).powi(2)
    } else { 0.0 };
    let matrix_compression = if q.sigma2_mpa < 0.0 {
        let term = q.sigma2_mpa / (2.0 * s.s12_mpa);
        let linear = ((s.yc_mpa / (2.0 * s.s12_mpa)).powi(2) - 1.0)
            * (q.sigma2_mpa / s.yc_mpa);
        term.powi(2) + linear + (q.tau12_mpa / s.s12_mpa).powi(2)
    } else { 0.0 };

    let candidates = [
        (HashinMode::FibreTension, fibre_tension),
        (HashinMode::FibreCompression, fibre_compression),
        (HashinMode::MatrixTension, matrix_tension),
        (HashinMode::MatrixCompression, matrix_compression),
    ];
    let (mode, governing_index) = candidates
        .into_iter()
        .max_by(|a, b| a.1.total_cmp(&b.1))
        .unwrap_or((HashinMode::None, 0.0));
    let governing_mode = if governing_index <= 0.0 { HashinMode::None } else { mode };

    Ok(HashinResult {
        fibre_tension,
        fibre_compression,
        matrix_tension,
        matrix_compression,
        governing_mode,
        governing_index,
    })
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FailureCriterion {
    TsaiWu,
    Hashin,
    MaxStress,
}

#[derive(Debug, Clone, PartialEq)]
pub struct AnalysisRequest {
    pub geometry_revision: String,
    pub case_kind: LoadCaseKind,
    pub material_card_id: Option<String>,
    pub laminate: Option<Laminate>,
    pub mesh: Option<MeshDefinition>,
    pub loads: NumericDefinitionStatus,
    pub boundary_conditions: BoundaryConditionStatus,
    pub failure_criteria: Vec<FailureCriterion>,
}

impl AnalysisRequest {
    pub fn new(geometry_revision: impl Into<String>, case_kind: LoadCaseKind) -> Self {
        Self {
            geometry_revision: geometry_revision.into(),
            case_kind,
            material_card_id: None,
            laminate: None,
            mesh: None,
            loads: NumericDefinitionStatus::PendingAuthority,
            boundary_conditions: BoundaryConditionStatus::PendingAuthority,
            failure_criteria: vec![FailureCriterion::TsaiWu, FailureCriterion::Hashin],
        }
    }

    pub fn solver_readiness(&self) -> ReadinessReport {
        let mut missing = Vec::new();
        if self.geometry_revision.trim().is_empty() {
            missing.push("geometry revision missing".into());
        }
        if self.material_card_id.as_deref().unwrap_or("").trim().is_empty() {
            missing.push("material card missing".into());
        }
        if self.laminate.is_none() {
            missing.push("laminate definition missing".into());
        }
        if self.mesh.is_none() {
            missing.push("mesh definition missing".into());
        }
        if self.loads != NumericDefinitionStatus::Governed {
            missing.push("load definition pending authority".into());
        }
        if self.boundary_conditions != BoundaryConditionStatus::Governed {
            missing.push("boundary condition definition pending authority".into());
        }
        ReadinessReport {
            state: if missing.is_empty() {
                SolverReadiness::Ready
            } else {
                SolverReadiness::Blocked
            },
            missing,
            assumed: Vec::new(),
            reference_only: Vec::new(),
        }
    }
}


#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SolverBackendKind {
    Calculix,
    Nastran,
    Abaqus,
    Ansys,
    Custom,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SolverRunRequest {
    pub case_id: String,
    pub working_directory: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SolverDeck {
    pub backend: SolverBackendKind,
    pub input_name: String,
    pub input_text: String,
    pub input_hash: String,
}

impl SolverDeck {
    pub fn validated(
        backend: SolverBackendKind,
        input_name: impl Into<String>,
        input_text: impl Into<String>,
        input_hash: impl Into<String>,
    ) -> Result<Self, CaeError> {
        let deck = Self {
            backend,
            input_name: input_name.into(),
            input_text: input_text.into(),
            input_hash: input_hash.into(),
        };
        if deck.input_name.trim().is_empty() {
            return Err(CaeError::InvalidEvidence("solver input name is required".into()));
        }
        if deck.input_text.trim().is_empty() {
            return Err(CaeError::InvalidEvidence("solver input text is required".into()));
        }
        if deck.input_hash.trim().is_empty() {
            return Err(CaeError::InvalidEvidence("solver input hash is required".into()));
        }
        Ok(deck)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SolverRunStatus {
    Completed,
    Failed,
    Refused,
}

pub trait SolverAdapter {
    fn backend(&self) -> SolverBackendKind;
    fn prepare(&self, request: &SolverRunRequest) -> Result<SolverDeck, String>;
    fn run(&self, deck: &SolverDeck) -> Result<SolverRunStatus, String>;
}

#[derive(Debug, Clone, PartialEq)]
pub struct CalculixOrthotropicMaterial {
    pub name: String,
    pub e1_mpa: f64,
    pub e2_mpa: f64,
    pub e3_mpa: f64,
    pub nu12: f64,
    pub nu13: f64,
    pub nu23: f64,
    pub g12_mpa: f64,
    pub g13_mpa: f64,
    pub g23_mpa: f64,
}

#[derive(Debug, Clone, PartialEq)]
pub struct CalculixCompositePly {
    pub thickness_mm: f64,
    pub material_name: String,
    pub orientation_deg: f64,
}

#[derive(Debug, Clone, PartialEq)]
pub struct CalculixConstraint {
    pub node_set: String,
    pub nodes: Vec<u32>,
    pub first_dof: u8,
    pub last_dof: u8,
    pub value: f64,
}

#[derive(Debug, Clone, PartialEq)]
pub struct CalculixLoad {
    pub node_set: String,
    pub nodes: Vec<u32>,
    pub dof: u8,
    pub magnitude: f64,
}

#[derive(Debug, Clone, PartialEq)]
pub struct CalculixCase {
    pub case_id: String,
    pub heading: String,
    pub nodes: Vec<(u32, [f64; 3])>,
    pub shell_elements: Vec<(u32, [u32; 8])>,
    pub materials: Vec<CalculixOrthotropicMaterial>,
    pub composite_plies: Vec<CalculixCompositePly>,
    pub constraints: Vec<CalculixConstraint>,
    pub loads: Vec<CalculixLoad>,
}

#[derive(Debug, Clone, Copy, Default)]
pub struct CalculixAdapter;

impl CalculixAdapter {
    pub fn prepare_case(
        &self,
        request: &SolverRunRequest,
        case: &CalculixCase,
    ) -> Result<SolverDeck, String> {
        validate_calculix_case(request, case)?;

        let mut deck = String::new();
        deck.push_str("*HEADING\n");
        deck.push_str(&format!("{} | {}\n", case.case_id, case.heading));
        deck.push_str("*NODE\n");
        for (id, xyz) in &case.nodes {
            deck.push_str(&format!("{id}, {:.9}, {:.9}, {:.9}\n", xyz[0], xyz[1], xyz[2]));
        }
        deck.push_str("*ELEMENT, TYPE=S8R, ELSET=FRAME\n");
        for (id, n) in &case.shell_elements {
            deck.push_str(&format!(
                "{id}, {}, {}, {}, {}, {}, {}, {}, {}\n",
                n[0], n[1], n[2], n[3], n[4], n[5], n[6], n[7]
            ));
        }

        for material in &case.materials {
            deck.push_str(&format!("*MATERIAL, NAME={}\n", material.name));
            deck.push_str("*ELASTIC, TYPE=ENGINEERING CONSTANTS\n");
            deck.push_str(&format!(
                "{:.9}, {:.9}, {:.9}, {:.9}, {:.9}, {:.9}, {:.9}, {:.9}\n",
                material.e1_mpa, material.e2_mpa, material.e3_mpa,
                material.nu12, material.nu13, material.nu23,
                material.g12_mpa, material.g13_mpa
            ));
            deck.push_str(&format!("{:.9}\n", material.g23_mpa));
        }

        for (index, ply) in case.composite_plies.iter().enumerate() {
            let orientation = format!("PLY_OR_{:03}", index + 1);
            deck.push_str(&format!("*ORIENTATION, NAME={orientation}, SYSTEM=RECTANGULAR\n"));
            deck.push_str("1.0, 0.0, 0.0, 0.0, 1.0, 0.0\n");
            deck.push_str(&format!("3, {:.9}\n", ply.orientation_deg));
        }

        deck.push_str("*SHELL SECTION, ELSET=FRAME, COMPOSITE\n");
        for (index, ply) in case.composite_plies.iter().enumerate() {
            let orientation = format!("PLY_OR_{:03}", index + 1);
            deck.push_str(&format!(
                "{:.9}, , {}, {}\n",
                ply.thickness_mm, ply.material_name, orientation
            ));
        }

        for constraint in &case.constraints {
            append_nset(&mut deck, &constraint.node_set, &constraint.nodes);
        }
        for load in &case.loads {
            append_nset(&mut deck, &load.node_set, &load.nodes);
        }

        deck.push_str("*STEP\n*STATIC\n");
        deck.push_str("*BOUNDARY\n");
        for bc in &case.constraints {
            deck.push_str(&format!(
                "{}, {}, {}, {:.9}\n", bc.node_set, bc.first_dof, bc.last_dof, bc.value
            ));
        }
        deck.push_str("*CLOAD\n");
        for load in &case.loads {
            deck.push_str(&format!(
                "{}, {}, {:.9}\n", load.node_set, load.dof, load.magnitude
            ));
        }
        deck.push_str("*NODE FILE\nU\n*EL FILE\nS,E\n*END STEP\n");

        let hash = stable_fnv1a64(deck.as_bytes());
        SolverDeck::validated(
            SolverBackendKind::Calculix,
            format!("{}.inp", case.case_id),
            deck,
            hash,
        )
        .map_err(|e| e.to_string())
    }
}

impl SolverAdapter for CalculixAdapter {
    fn backend(&self) -> SolverBackendKind {
        SolverBackendKind::Calculix
    }

    fn prepare(&self, _request: &SolverRunRequest) -> Result<SolverDeck, String> {
        Err("CalculiX preparation requires a governed CalculixCase; use prepare_case".into())
    }

    fn run(&self, _deck: &SolverDeck) -> Result<SolverRunStatus, String> {
        Err("CalculiX execution requires an explicit executable and working directory".into())
    }
}

pub fn execute_calculix(
    executable: &std::path::Path,
    working_directory: &std::path::Path,
    deck: &SolverDeck,
) -> Result<SolverRunStatus, String> {
    if deck.backend != SolverBackendKind::Calculix {
        return Err("solver deck is not a CalculiX deck".into());
    }
    std::fs::create_dir_all(working_directory).map_err(|e| e.to_string())?;
    let input_path = working_directory.join(&deck.input_name);
    std::fs::write(&input_path, &deck.input_text).map_err(|e| e.to_string())?;
    let job = input_path
        .file_stem()
        .and_then(|s| s.to_str())
        .ok_or_else(|| "invalid CalculiX input filename".to_string())?;
    let status = std::process::Command::new(executable)
        .arg(job)
        .current_dir(working_directory)
        .status()
        .map_err(|e| e.to_string())?;
    Ok(if status.success() { SolverRunStatus::Completed } else { SolverRunStatus::Failed })
}

fn append_nset(deck: &mut String, name: &str, nodes: &[u32]) {
    deck.push_str(&format!("*NSET, NSET={name}\n"));
    for chunk in nodes.chunks(16) {
        let line = chunk.iter().map(u32::to_string).collect::<Vec<_>>().join(", ");
        deck.push_str(&line);
        deck.push('\n');
    }
}

fn validate_calculix_case(request: &SolverRunRequest, case: &CalculixCase) -> Result<(), String> {
    if request.case_id.trim().is_empty() || case.case_id.trim().is_empty() {
        return Err("CalculiX case id is required".into());
    }
    if request.case_id != case.case_id {
        return Err("solver request case id does not match CalculiX case".into());
    }
    if case.nodes.len() < 8 || case.shell_elements.is_empty() {
        return Err("CalculiX composite shell case requires S8R mesh nodes and elements".into());
    }
    if case.materials.is_empty() {
        return Err("CalculiX case requires at least one orthotropic material".into());
    }
    if case.composite_plies.is_empty() {
        return Err("CalculiX composite shell case requires at least one ply".into());
    }
    if case.constraints.is_empty() {
        return Err("CalculiX case requires governed boundary constraints".into());
    }
    if case.loads.is_empty() {
        return Err("CalculiX case requires governed loads".into());
    }
    let material_names: BTreeSet<_> = case.materials.iter().map(|m| m.name.as_str()).collect();
    for material in &case.materials {
        let values = [
            material.e1_mpa, material.e2_mpa, material.e3_mpa, material.g12_mpa,
            material.g13_mpa, material.g23_mpa,
        ];
        if material.name.trim().is_empty() || values.iter().any(|v| !v.is_finite() || *v <= 0.0) {
            return Err("CalculiX orthotropic material contains invalid modulus data".into());
        }
        if [material.nu12, material.nu13, material.nu23].iter().any(|v| !v.is_finite()) {
            return Err("CalculiX orthotropic material contains invalid Poisson ratio".into());
        }
    }
    for ply in &case.composite_plies {
        if !ply.thickness_mm.is_finite() || ply.thickness_mm <= 0.0 || !ply.orientation_deg.is_finite() {
            return Err("CalculiX composite ply contains invalid thickness or orientation".into());
        }
        if !material_names.contains(ply.material_name.as_str()) {
            return Err(format!("CalculiX ply references unknown material {}", ply.material_name));
        }
    }
    for bc in &case.constraints {
        if bc.node_set.trim().is_empty() || bc.nodes.is_empty() || bc.first_dof == 0 || bc.last_dof < bc.first_dof || bc.last_dof > 6 || !bc.value.is_finite() {
            return Err("CalculiX boundary constraint is invalid".into());
        }
    }
    for load in &case.loads {
        if load.node_set.trim().is_empty() || load.nodes.is_empty() || load.dof == 0 || load.dof > 6 || !load.magnitude.is_finite() {
            return Err("CalculiX load is invalid".into());
        }
    }
    Ok(())
}

fn stable_fnv1a64(bytes: &[u8]) -> String {
    let mut hash: u64 = 0xcbf29ce484222325;
    for byte in bytes {
        hash ^= u64::from(*byte);
        hash = hash.wrapping_mul(0x100000001b3);
    }
    format!("fnv1a64:{hash:016x}")
}
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SolverIdentity {
    pub name: String,
    pub version: String,
    pub input_hash: String,
}

impl SolverIdentity {
    pub fn new(
        name: impl Into<String>,
        version: impl Into<String>,
        input_hash: impl Into<String>,
    ) -> Result<Self, CaeError> {
        let identity = Self {
            name: name.into(),
            version: version.into(),
            input_hash: input_hash.into(),
        };
        if identity.name.trim().is_empty()
            || identity.version.trim().is_empty()
            || identity.input_hash.trim().is_empty()
        {
            return Err(CaeError::InvalidEvidence(
                "solver name, version and input hash are required".into(),
            ));
        }
        Ok(identity)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AnalysisLifecycleState {
    Draft,
    SolvedUnvalidated,
    Validated,
    Released,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AnalysisLifecycle {
    state: AnalysisLifecycleState,
}

impl Default for AnalysisLifecycle {
    fn default() -> Self {
        Self {
            state: AnalysisLifecycleState::Draft,
        }
    }
}

impl AnalysisLifecycle {
    pub fn state(&self) -> AnalysisLifecycleState {
        self.state
    }

    pub fn mark_solved(&mut self) -> Result<(), CaeError> {
        match self.state {
            AnalysisLifecycleState::Draft => {
                self.state = AnalysisLifecycleState::SolvedUnvalidated;
                Ok(())
            }
            other => Err(CaeError::InvalidTransition(format!(
                "cannot mark solved from state {other:?}"
            ))),
        }
    }

    pub fn validate(&mut self, evidence: &AnalysisEvidence) -> Result<(), CaeError> {
        if self.state != AnalysisLifecycleState::SolvedUnvalidated {
            return Err(CaeError::InvalidTransition(
                "validation requires SOLVED_UNVALIDATED state".into(),
            ));
        }
        let missing = evidence.missing_provenance();
        if !missing.is_empty() {
            return Err(CaeError::InvalidEvidence(format!(
                "analysis evidence incomplete: {}",
                missing.join("; ")
            )));
        }
        self.state = AnalysisLifecycleState::Validated;
        Ok(())
    }

    pub fn release(&mut self) -> Result<(), CaeError> {
        if self.state != AnalysisLifecycleState::Validated {
            return Err(CaeError::InvalidTransition(
                "release requires VALIDATED state".into(),
            ));
        }
        self.state = AnalysisLifecycleState::Released;
        Ok(())
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ResultQualification {
    Unqualified,
    EvidenceComplete,
}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct AnalysisResult {
    pub max_displacement_mm: Option<f64>,
    pub max_stress_mpa: Option<f64>,
    pub max_strain: Option<f64>,
    pub max_failure_index: Option<f64>,
    pub evidence: Option<AnalysisEvidence>,
}

impl AnalysisResult {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn qualification(&self) -> ResultQualification {
        match &self.evidence {
            Some(evidence) if evidence.missing_provenance().is_empty() => {
                ResultQualification::EvidenceComplete
            }
            _ => ResultQualification::Unqualified,
        }
    }
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct AnalysisEvidence {
    pub geometry_revision: Option<String>,
    pub material_revision: Option<String>,
    pub laminate_revision: Option<String>,
    pub mesh_hash: Option<String>,
    pub case_id: Option<String>,
    pub solver: Option<SolverIdentity>,
    pub result_hash: Option<String>,
}

impl AnalysisEvidence {
    pub fn missing_provenance(&self) -> Vec<String> {
        let mut missing = Vec::new();
        if blank(&self.geometry_revision) {
            missing.push("geometry revision missing".into());
        }
        if blank(&self.material_revision) {
            missing.push("material revision missing".into());
        }
        if blank(&self.laminate_revision) {
            missing.push("laminate revision missing".into());
        }
        if blank(&self.mesh_hash) {
            missing.push("mesh hash missing".into());
        }
        if blank(&self.case_id) {
            missing.push("case id missing".into());
        }
        if self.solver.is_none() {
            missing.push("solver identity missing".into());
        }
        if blank(&self.result_hash) {
            missing.push("result hash missing".into());
        }
        missing
    }
}

fn blank(value: &Option<String>) -> bool {
    value.as_deref().unwrap_or("").trim().is_empty()
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CaeError {
    InvalidProperty(String),
    InvalidLaminate(String),
    InvalidMesh(String),
    InvalidEvidence(String),
    InvalidTransition(String),
    InvalidFailureInput(String),
}

impl fmt::Display for CaeError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidProperty(message)
            | Self::InvalidLaminate(message)
            | Self::InvalidMesh(message)
            | Self::InvalidEvidence(message)
            | Self::InvalidTransition(message)
            | Self::InvalidFailureInput(message) => f.write_str(message),
        }
    }
}

impl std::error::Error for CaeError {}
