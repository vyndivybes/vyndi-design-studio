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
}

impl fmt::Display for CaeError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidProperty(message)
            | Self::InvalidLaminate(message)
            | Self::InvalidMesh(message)
            | Self::InvalidEvidence(message)
            | Self::InvalidTransition(message) => f.write_str(message),
        }
    }
}

impl std::error::Error for CaeError {}
