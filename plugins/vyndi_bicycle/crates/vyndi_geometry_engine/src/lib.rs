//! Pure VYNDI bicycle geometry domain engine.
//!
//! This crate deliberately has no dependency on OpenCADStudio. It owns the
//! frozen geometry authority, working-design overrides, and validation state.

use std::fmt;
use std::str::FromStr;

pub const FROZEN_GEOMETRY_BASELINE_REV: &str = "VEDM-301 Rev 5.3.8";
pub const ACTIVE_DEVELOPMENT_REV: &str = "VEDM-301 Rev 5.3.9 Candidate E-K75";
/// Backward-compatible name used by plugin/status surfaces. The active CAD/FEA
/// branch is E-K75; its rider-fit datums remain inherited from the frozen 5.3.8 baseline.
pub const GEOMETRY_AUTHORITY_REV: &str = ACTIVE_DEVELOPMENT_REV;
pub const TYRE_WIDTH_BASIS_MM: f64 = 35.0;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ConfigurationStatus {
    FrozenBaseline,
    ActiveDevelopment,
    NotReleased,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ConfigurationControl {
    pub frozen_geometry_baseline: &'static str,
    pub active_development_branch: &'static str,
    pub active_status: ConfigurationStatus,
    pub release_status: ConfigurationStatus,
}

pub fn configuration_control() -> ConfigurationControl {
    ConfigurationControl {
        frozen_geometry_baseline: FROZEN_GEOMETRY_BASELINE_REV,
        active_development_branch: ACTIVE_DEVELOPMENT_REV,
        active_status: ConfigurationStatus::ActiveDevelopment,
        release_status: ConfigurationStatus::NotReleased,
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum FrameSize {
    Xs,
    S,
    M,
    L,
    Xl,
}

impl FrameSize {
    pub const ALL: [Self; 5] = [Self::Xs, Self::S, Self::M, Self::L, Self::Xl];
}

impl fmt::Display for FrameSize {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let text = match self {
            Self::Xs => "XS",
            Self::S => "S",
            Self::M => "M",
            Self::L => "L",
            Self::Xl => "XL",
        };
        f.write_str(text)
    }
}

impl FromStr for FrameSize {
    type Err = DomainError;

    fn from_str(value: &str) -> Result<Self, Self::Err> {
        match value.trim().to_ascii_uppercase().as_str() {
            "XS" => Ok(Self::Xs),
            "S" => Ok(Self::S),
            "M" => Ok(Self::M),
            "L" => Ok(Self::L),
            "XL" => Ok(Self::Xl),
            other => Err(DomainError::InvalidSize(other.to_string())),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AuthorityStatus {
    Frozen,
    ActiveDevelopment,
    Candidate,
    Unresolved,
    WorkingOverride,
}

#[derive(Debug, Clone, PartialEq)]
pub struct FrameGeometry {
    /// Active CAD/FEA development configuration.
    pub authority_revision: &'static str,
    /// Frozen source of the rider-fit / handling datums carried into E-K75.
    pub frozen_baseline_revision: &'static str,
    pub status: AuthorityStatus,
    pub stack_mm: f64,
    pub reach_mm: f64,
    pub head_tube_length_mm: f64,
    pub seat_tube_length_mm: f64,
    pub seat_tube_angle_deg: f64,
    pub head_tube_angle_deg: f64,
    pub effective_top_tube_mm: f64,
    pub chainstay_mm: f64,
    pub bb_drop_mm: f64,
    pub dss_seatstay_drop_mm: f64,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct CandidateDimension {
    pub value_mm: f64,
    pub status: AuthorityStatus,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct WheelEnvelope {
    pub tyre_width_basis_mm: f64,
    pub cad_envelope_width_mm: Option<f64>,
    pub wheel_diameter_mm: Option<f64>,
    pub wheel_radius_mm: Option<f64>,
    pub status: AuthorityStatus,
}

pub fn wheel_envelope() -> WheelEnvelope {
    WheelEnvelope {
        tyre_width_basis_mm: TYRE_WIDTH_BASIS_MM,
        cad_envelope_width_mm: Some(39.0),
        wheel_diameter_mm: Some(689.4),
        wheel_radius_mm: Some(344.7),
        status: AuthorityStatus::Candidate,
    }
}

pub fn geometry_for(size: FrameSize) -> FrameGeometry {
    let (stack, reach, ht, st, sta, hta, ett, chainstay, bb_drop, dss_drop) = match size {
        FrameSize::Xs => (520.0, 365.0, 85.0, 450.0, 74.5, 71.0, 518.0, 415.0, 75.0, 55.0),
        FrameSize::S => (538.0, 376.0, 100.0, 478.0, 74.0, 71.5, 532.0, 415.0, 75.0, 57.5),
        FrameSize::M => (555.0, 388.0, 120.0, 505.0, 73.7, 72.0, 548.0, 418.0, 75.0, 60.0),
        FrameSize::L => (578.0, 398.0, 145.0, 535.0, 73.3, 72.3, 563.0, 420.0, 75.0, 63.0),
        FrameSize::Xl => (602.0, 408.0, 170.0, 565.0, 73.0, 72.5, 578.0, 422.0, 75.0, 66.0),
    };

    FrameGeometry {
        authority_revision: ACTIVE_DEVELOPMENT_REV,
        frozen_baseline_revision: FROZEN_GEOMETRY_BASELINE_REV,
        status: AuthorityStatus::ActiveDevelopment,
        stack_mm: stack,
        reach_mm: reach,
        head_tube_length_mm: ht,
        seat_tube_length_mm: st,
        seat_tube_angle_deg: sta,
        head_tube_angle_deg: hta,
        effective_top_tube_mm: ett,
        chainstay_mm: chainstay,
        bb_drop_mm: bb_drop,
        dss_seatstay_drop_mm: dss_drop,
    }
}

pub fn fork_offset_for(size: FrameSize) -> CandidateDimension {
    let value_mm = match size {
        FrameSize::Xs => 54.8,
        FrameSize::S => 52.4,
        FrameSize::M => 50.5,
        FrameSize::L => 49.9,
        FrameSize::Xl => 47.8,
    };

    CandidateDimension {
        value_mm,
        status: AuthorityStatus::Candidate,
    }
}


#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ForkDevelopmentDatum {
    pub datum_derived_direct_ac_mm: f64,
    pub cad_study_min_mm: f64,
    pub cad_study_max_mm: f64,
    pub offset_mm: f64,
    pub status: AuthorityStatus,
}

pub fn fork_development_for(size: FrameSize) -> ForkDevelopmentDatum {
    let (derived, min, max, offset) = match size {
        FrameSize::Xs => (407.2, 408.0, 408.0, 54.8),
        FrameSize::S => (408.1, 408.0, 408.0, 52.4),
        FrameSize::M => (403.3, 403.0, 403.0, 50.5),
        FrameSize::L => (401.0, 400.0, 401.0, 49.9),
        FrameSize::Xl => (399.5, 400.0, 400.0, 47.8),
    };
    ForkDevelopmentDatum {
        datum_derived_direct_ac_mm: derived,
        cad_study_min_mm: min,
        cad_study_max_mm: max,
        offset_mm: offset,
        status: AuthorityStatus::Candidate,
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ReliefStation {
    pub normalized_station: f64,
    pub rearward_bias_mm: f64,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Ek75DownTubeSpec {
    pub retained_chord_mm: f64,
    pub max_lateral_thickness_mm: f64,
    pub truncation_ratio: f64,
    pub parent_chord_mm: f64,
    pub nominal_trailing_face_mm: f64,
    pub junction_offset_nominal_mm: f64,
    pub junction_offset_min_mm: f64,
    pub junction_offset_max_mm: f64,
    pub static_tyre_gap_min_mm: f64,
    pub preferred_tyre_gap_min_mm: f64,
    pub preferred_tyre_gap_max_mm: f64,
    pub relief: Vec<ReliefStation>,
}

pub fn ek75_down_tube_spec() -> Ek75DownTubeSpec {
    Ek75DownTubeSpec {
        retained_chord_mm: 62.0,
        max_lateral_thickness_mm: 17.7,
        truncation_ratio: 0.75,
        parent_chord_mm: 62.0 / 0.75,
        nominal_trailing_face_mm: 9.21,
        junction_offset_nominal_mm: 8.0,
        junction_offset_min_mm: 6.0,
        junction_offset_max_mm: 10.0,
        static_tyre_gap_min_mm: 7.0,
        preferred_tyre_gap_min_mm: 10.0,
        preferred_tyre_gap_max_mm: 12.0,
        relief: vec![
            ReliefStation { normalized_station: 0.05, rearward_bias_mm: 0.0 },
            ReliefStation { normalized_station: 0.15, rearward_bias_mm: 2.0 },
            ReliefStation { normalized_station: 0.25, rearward_bias_mm: 4.0 },
            ReliefStation { normalized_station: 0.35, rearward_bias_mm: 2.0 },
            ReliefStation { normalized_station: 0.45, rearward_bias_mm: 0.0 },
        ],
    }
}

/// Closed 2D K75 Kammtail section in local chord/lateral coordinates.
///
/// The section is generated from the controlled parent thickness law and cut at
/// x/C=0.75. The returned polygon closes with an explicit repeated first point.
pub fn k75_profile_points(samples_per_side: usize) -> Result<Vec<[f64; 2]>, DomainError> {
    if samples_per_side < 4 {
        return Err(DomainError::InvalidReferenceGeometry(
            "K75 profile requires at least 4 samples per side".to_string(),
        ));
    }
    let spec = ek75_down_tube_spec();
    let c_parent = spec.parent_chord_mm;
    let t = spec.max_lateral_thickness_mm / c_parent;
    let x_end = spec.truncation_ratio;

    let half_thickness = |x: f64| {
        5.0 * t * c_parent * (
            0.2969 * x.sqrt()
            - 0.1260 * x
            - 0.3516 * x.powi(2)
            + 0.2843 * x.powi(3)
            - 0.1036 * x.powi(4)
        )
    };

    let mut upper = Vec::with_capacity(samples_per_side + 1);
    for i in 0..=samples_per_side {
        let xn = x_end * (i as f64) / (samples_per_side as f64);
        upper.push([xn * c_parent, half_thickness(xn)]);
    }
    let mut points = upper;
    for i in (0..=samples_per_side).rev() {
        let xn = x_end * (i as f64) / (samples_per_side as f64);
        points.push([xn * c_parent, -half_thickness(xn)]);
    }
    if let Some(first) = points.first().copied() {
        points.push(first);
    }
    Ok(points)
}



#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ReferenceKind {
    Stack,
    Reach,
    HeadTube,
    SeatTubeAxis,
    EffectiveTopTube,
    Chainstay,
    BbDrop,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ReferenceSegment {
    pub kind: ReferenceKind,
    pub start: [f64; 3],
    pub end: [f64; 3],
}

#[derive(Debug, Clone, PartialEq)]
pub struct ReferenceSkeleton {
    pub bb_center: [f64; 3],
    pub head_tube_top: [f64; 3],
    pub head_tube_bottom: [f64; 3],
    pub rear_axle: [f64; 3],
    pub front_axle: Option<[f64; 3]>,
    pub wheel_radius_mm: Option<f64>,
    pub segments: Vec<ReferenceSegment>,
}

/// Build an authority-safe 2D datum skeleton in the XY plane.
///
/// The rear axle is derivable from chainstay length and BB drop. The front
/// axle and wheel radius are deliberately omitted until fork A-C / wheel
/// authority is closed.
pub fn reference_skeleton(g: &FrameGeometry) -> Result<ReferenceSkeleton, DomainError> {
    if g.chainstay_mm <= g.bb_drop_mm {
        return Err(DomainError::InvalidReferenceGeometry(
            "chainstay must be greater than BB drop to locate the rear axle".to_string(),
        ));
    }

    let bb = [0.0, 0.0, 0.0];
    let stack_top = [0.0, g.stack_mm, 0.0];
    let head_top = [g.reach_mm, g.stack_mm, 0.0];

    let hta = g.head_tube_angle_deg.to_radians();
    let head_bottom = [
        head_top[0] + g.head_tube_length_mm * hta.cos(),
        head_top[1] - g.head_tube_length_mm * hta.sin(),
        0.0,
    ];

    // Seat-tube axis through the BB, evaluated at the stack datum height.
    let sta = g.seat_tube_angle_deg.to_radians();
    let seat_axis_at_stack = [-g.stack_mm / sta.tan(), g.stack_mm, 0.0];

    // ETT is a horizontal datum and is intentionally independent from the
    // seat-axis intersection because published bicycle geometry conventions
    // can use different tube/axis reference points.
    let ett_start = [head_top[0] - g.effective_top_tube_mm, head_top[1], 0.0];

    let rear_dx = (g.chainstay_mm.powi(2) - g.bb_drop_mm.powi(2)).sqrt();
    let rear_axle = [-rear_dx, g.bb_drop_mm, 0.0];
    let bb_drop_top = [0.0, g.bb_drop_mm, 0.0];

    let segments = vec![
        ReferenceSegment { kind: ReferenceKind::Stack, start: bb, end: stack_top },
        ReferenceSegment { kind: ReferenceKind::Reach, start: stack_top, end: head_top },
        ReferenceSegment { kind: ReferenceKind::HeadTube, start: head_top, end: head_bottom },
        ReferenceSegment { kind: ReferenceKind::SeatTubeAxis, start: bb, end: seat_axis_at_stack },
        ReferenceSegment { kind: ReferenceKind::EffectiveTopTube, start: ett_start, end: head_top },
        ReferenceSegment { kind: ReferenceKind::Chainstay, start: bb, end: rear_axle },
        ReferenceSegment { kind: ReferenceKind::BbDrop, start: bb, end: bb_drop_top },
    ];

    Ok(ReferenceSkeleton {
        bb_center: bb,
        head_tube_top: head_top,
        head_tube_bottom: head_bottom,
        rear_axle,
        front_axle: None,
        wheel_radius_mm: wheel_envelope().wheel_radius_mm,
        segments,
    })
}


pub fn ek75_down_tube_axis(g: &FrameGeometry) -> Result<FrameMember, DomainError> {
    let reference = reference_skeleton(g)?;
    let spec = ek75_down_tube_spec();
    let angle = g.head_tube_angle_deg.to_radians();
    let raised_junction = [
        reference.head_tube_bottom[0] - spec.junction_offset_nominal_mm * angle.cos(),
        reference.head_tube_bottom[1] + spec.junction_offset_nominal_mm * angle.sin(),
        reference.head_tube_bottom[2],
    ];
    Ok(FrameMember {
        kind: FrameMemberKind::DownTube,
        start: reference.bb_center,
        end: raised_junction,
        status: GovernanceStatus::Governed,
    })
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GovernanceStatus {
    Governed,
    PendingAuthority,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FrameMemberKind {
    SeatTubeAxis,
    TopTubeDatum,
    DownTube,
    HeadTube,
    Chainstay,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct FrameMember {
    pub kind: FrameMemberKind,
    pub start: [f64; 3],
    pub end: [f64; 3],
    pub status: GovernanceStatus,
}

#[derive(Debug, Clone, PartialEq)]
pub struct FrameCenterlineStudy {
    pub members: Vec<FrameMember>,
    pub ett_seat_point: [f64; 3],
    pub seat_axis_at_stack: [f64; 3],
    pub ett_sta_closure_residual_mm: f64,
    pub seatstay: Option<FrameMember>,
    pub seatstay_status: GovernanceStatus,
    pub front_axle: Option<[f64; 3]>,
}

/// Build a governed frame-centerline study without forcing incompatible
/// geometry datums to close.
///
/// ETT and STA are preserved independently. Their signed X residual at the
/// stack plane is reported for audit instead of silently moving either datum.
/// The DSS+ seatstay is withheld until its drop/junction authority is frozen.
pub fn frame_centerline_study(
    g: &FrameGeometry,
) -> Result<FrameCenterlineStudy, DomainError> {
    let reference = reference_skeleton(g)?;
    let seat_axis_at_stack = reference
        .segments
        .iter()
        .find(|s| s.kind == ReferenceKind::SeatTubeAxis)
        .map(|s| s.end)
        .ok_or_else(|| {
            DomainError::InvalidReferenceGeometry(
                "seat-tube axis reference is unavailable".to_string(),
            )
        })?;
    let ett_seat_point = [g.reach_mm - g.effective_top_tube_mm, g.stack_mm, 0.0];
    let closure = ett_seat_point[0] - seat_axis_at_stack[0];

    let members = vec![
        FrameMember {
            kind: FrameMemberKind::SeatTubeAxis,
            start: reference.bb_center,
            end: seat_axis_at_stack,
            status: GovernanceStatus::Governed,
        },
        FrameMember {
            kind: FrameMemberKind::TopTubeDatum,
            start: ett_seat_point,
            end: reference.head_tube_top,
            status: GovernanceStatus::Governed,
        },
        ek75_down_tube_axis(g)?,
        FrameMember {
            kind: FrameMemberKind::HeadTube,
            start: reference.head_tube_top,
            end: reference.head_tube_bottom,
            status: GovernanceStatus::Governed,
        },
        FrameMember {
            kind: FrameMemberKind::Chainstay,
            start: reference.bb_center,
            end: reference.rear_axle,
            status: GovernanceStatus::Governed,
        },
    ];

    Ok(FrameCenterlineStudy {
        members,
        ett_seat_point,
        seat_axis_at_stack,
        ett_sta_closure_residual_mm: closure,
        seatstay: None,
        seatstay_status: GovernanceStatus::PendingAuthority,
        front_axle: None,
    })
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GeometryField {
    Stack,
    Reach,
    HeadTubeLength,
    SeatTubeAngle,
    HeadTubeAngle,
    EffectiveTopTube,
    Chainstay,
    BbDrop,
}

impl GeometryField {
    pub fn label(self) -> &'static str {
        match self {
            Self::Stack => "stack",
            Self::Reach => "reach",
            Self::HeadTubeLength => "head_tube_length",
            Self::SeatTubeAngle => "seat_tube_angle",
            Self::HeadTubeAngle => "head_tube_angle",
            Self::EffectiveTopTube => "effective_top_tube",
            Self::Chainstay => "chainstay",
            Self::BbDrop => "bb_drop",
        }
    }
}

impl FromStr for GeometryField {
    type Err = DomainError;

    fn from_str(value: &str) -> Result<Self, Self::Err> {
        match value.trim().to_ascii_lowercase().as_str() {
            "stack" => Ok(Self::Stack),
            "reach" => Ok(Self::Reach),
            "ht" | "head_tube" | "head_tube_length" => Ok(Self::HeadTubeLength),
            "sta" | "seat_angle" | "seat_tube_angle" => Ok(Self::SeatTubeAngle),
            "hta" | "head_angle" | "head_tube_angle" => Ok(Self::HeadTubeAngle),
            "ett" | "effective_top_tube" => Ok(Self::EffectiveTopTube),
            "cs" | "chainstay" => Ok(Self::Chainstay),
            "bb" | "bb_drop" => Ok(Self::BbDrop),
            other => Err(DomainError::InvalidField(other.to_string())),
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct FrameDesign {
    pub size: FrameSize,
    pub authority: FrameGeometry,
    pub working: FrameGeometry,
}

impl FrameDesign {
    pub fn new(size: FrameSize) -> Self {
        let authority = geometry_for(size);
        Self {
            size,
            working: authority.clone(),
            authority,
        }
    }

    pub fn is_modified(&self) -> bool {
        self.working != self.authority
    }

    fn edit(&mut self, field: GeometryField, value: f64) -> Result<(), DomainError> {
        validate_edit(field, value)?;

        match field {
            GeometryField::Stack => self.working.stack_mm = value,
            GeometryField::Reach => self.working.reach_mm = value,
            GeometryField::HeadTubeLength => self.working.head_tube_length_mm = value,
            GeometryField::SeatTubeAngle => self.working.seat_tube_angle_deg = value,
            GeometryField::HeadTubeAngle => self.working.head_tube_angle_deg = value,
            GeometryField::EffectiveTopTube => self.working.effective_top_tube_mm = value,
            GeometryField::Chainstay => self.working.chainstay_mm = value,
            GeometryField::BbDrop => self.working.bb_drop_mm = value,
        }

        self.working.status = AuthorityStatus::ActiveDevelopment;
        if self.working != self.authority {
            self.working.status = AuthorityStatus::WorkingOverride;
        }
        Ok(())
    }
}


pub const FRAME_STATE_SCHEMA_VERSION: u32 = 1;

#[derive(Debug, Clone, PartialEq)]
pub struct FrameStateRecord {
    pub schema_version: u32,
    pub size: FrameSize,
    pub authority_revision: String,
    pub stack_mm: f64,
    pub reach_mm: f64,
    pub head_tube_length_mm: f64,
    pub seat_tube_angle_deg: f64,
    pub head_tube_angle_deg: f64,
    pub effective_top_tube_mm: f64,
    pub chainstay_mm: f64,
    pub bb_drop_mm: f64,
    pub hash: String,
}

impl FrameStateRecord {
    pub fn from_design(design: &FrameDesign) -> Self {
        let mut state = Self {
            schema_version: FRAME_STATE_SCHEMA_VERSION,
            size: design.size,
            authority_revision: design.working.authority_revision.to_string(),
            stack_mm: design.working.stack_mm,
            reach_mm: design.working.reach_mm,
            head_tube_length_mm: design.working.head_tube_length_mm,
            seat_tube_angle_deg: design.working.seat_tube_angle_deg,
            head_tube_angle_deg: design.working.head_tube_angle_deg,
            effective_top_tube_mm: design.working.effective_top_tube_mm,
            chainstay_mm: design.working.chainstay_mm,
            bb_drop_mm: design.working.bb_drop_mm,
            hash: String::new(),
        };
        state.rehash();
        state
    }

    fn payload(&self) -> String {
        format!(
            "VYNDI_FRAME_STATE_V{}|size={}|authority={}|stack={:.6}|reach={:.6}|ht={:.6}|sta={:.6}|hta={:.6}|ett={:.6}|cs={:.6}|bb={:.6}",
            self.schema_version,
            self.size,
            self.authority_revision,
            self.stack_mm,
            self.reach_mm,
            self.head_tube_length_mm,
            self.seat_tube_angle_deg,
            self.head_tube_angle_deg,
            self.effective_top_tube_mm,
            self.chainstay_mm,
            self.bb_drop_mm
        )
    }

    fn computed_hash(&self) -> String {
        let mut hash: u64 = 0xcbf29ce484222325;
        for byte in self.payload().as_bytes() {
            hash ^= u64::from(*byte);
            hash = hash.wrapping_mul(0x100000001b3);
        }
        format!("fnv1a64:{hash:016x}")
    }

    pub fn rehash(&mut self) {
        self.hash = self.computed_hash();
    }

    pub fn verify_hash(&self) -> bool {
        self.hash == self.computed_hash()
    }

    pub fn encode(&self) -> String {
        format!("{}|hash={}", self.payload(), self.hash)
    }

    pub fn decode(encoded: &str) -> Result<Self, DomainError> {
        let mut parts = encoded.split('|');
        let Some(header) = parts.next() else {
            return Err(DomainError::InvalidState("empty frame state".to_string()));
        };
        let expected_header = format!("VYNDI_FRAME_STATE_V{}", FRAME_STATE_SCHEMA_VERSION);
        if header != expected_header {
            return Err(DomainError::InvalidState(format!(
                "unsupported frame-state schema '{header}'"
            )));
        }

        let mut values = std::collections::BTreeMap::new();
        for part in parts {
            let Some((key, value)) = part.split_once('=') else {
                return Err(DomainError::InvalidState(format!(
                    "invalid frame-state token '{part}'"
                )));
            };
            values.insert(key.to_string(), value.to_string());
        }

        let required = |key: &str| -> Result<String, DomainError> {
            values
                .get(key)
                .cloned()
                .ok_or_else(|| DomainError::InvalidState(format!("missing frame-state field '{key}'")))
        };
        let number = |key: &str| -> Result<f64, DomainError> {
            required(key)?
                .parse::<f64>()
                .map_err(|_| DomainError::InvalidState(format!("invalid numeric frame-state field '{key}'")))
        };

        let mut state = Self {
            schema_version: FRAME_STATE_SCHEMA_VERSION,
            size: FrameSize::from_str(&required("size")?)?,
            authority_revision: required("authority")?,
            stack_mm: number("stack")?,
            reach_mm: number("reach")?,
            head_tube_length_mm: number("ht")?,
            seat_tube_angle_deg: number("sta")?,
            head_tube_angle_deg: number("hta")?,
            effective_top_tube_mm: number("ett")?,
            chainstay_mm: number("cs")?,
            bb_drop_mm: number("bb")?,
            hash: required("hash")?,
        };

        if !state.verify_hash() {
            return Err(DomainError::InvalidState(
                "frame-state hash mismatch; record may be stale or modified".to_string(),
            ));
        }
        // Canonicalize an otherwise valid decoded record.
        state.rehash();
        Ok(state)
    }
}

fn validate_edit(field: GeometryField, value: f64) -> Result<(), DomainError> {
    if !value.is_finite() {
        return Err(DomainError::InvalidValue {
            field,
            value,
            reason: "must be finite",
        });
    }

    match field {
        GeometryField::SeatTubeAngle | GeometryField::HeadTubeAngle => {
            if !(0.0..90.0).contains(&value) {
                return Err(DomainError::InvalidValue {
                    field,
                    value,
                    reason: "angle must be greater than 0 and less than 90 degrees",
                });
            }
        }
        _ if value <= 0.0 => {
            return Err(DomainError::InvalidValue {
                field,
                value,
                reason: "length must be greater than 0 mm",
            });
        }
        _ => {}
    }

    Ok(())
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ValidationState {
    Invalid,
    ModelValidNotReleaseReady,
    ReleaseReady,
}

#[derive(Debug, Clone, PartialEq)]
pub struct ValidationReport {
    pub state: ValidationState,
    pub model_valid: bool,
    pub release_ready: bool,
    pub deviations: Vec<String>,
    pub unresolved: Vec<String>,
    pub candidates: Vec<String>,
}

#[derive(Debug, Default)]
pub struct FrameSession {
    current: Option<FrameDesign>,
}

impl FrameSession {
    pub fn new_frame(&mut self, size: FrameSize) -> &FrameDesign {
        self.current = Some(FrameDesign::new(size));
        self.current.as_ref().expect("frame inserted")
    }

    pub fn current(&self) -> Option<&FrameDesign> {
        self.current.as_ref()
    }

    pub fn restore_state(&mut self, state: &FrameStateRecord) -> Result<&FrameDesign, DomainError> {
        if !state.verify_hash() {
            return Err(DomainError::InvalidState(
                "frame-state hash mismatch".to_string(),
            ));
        }
        if state.authority_revision != ACTIVE_DEVELOPMENT_REV {
            return Err(DomainError::InvalidState(format!(
                "frame state authority '{}' does not match active development authority '{}'",
                state.authority_revision, ACTIVE_DEVELOPMENT_REV
            )));
        }

        let mut candidate = FrameDesign::new(state.size);
        for (field, value) in [
            (GeometryField::Stack, state.stack_mm),
            (GeometryField::Reach, state.reach_mm),
            (GeometryField::HeadTubeLength, state.head_tube_length_mm),
            (GeometryField::SeatTubeAngle, state.seat_tube_angle_deg),
            (GeometryField::HeadTubeAngle, state.head_tube_angle_deg),
            (GeometryField::EffectiveTopTube, state.effective_top_tube_mm),
            (GeometryField::Chainstay, state.chainstay_mm),
            (GeometryField::BbDrop, state.bb_drop_mm),
        ] {
            candidate.edit(field, value)?;
        }
        self.current = Some(candidate);
        self.current.as_ref().ok_or(DomainError::NoActiveFrame)
    }

    pub fn edit(&mut self, field: GeometryField, value: f64) -> Result<(), DomainError> {
        let design = self.current.as_mut().ok_or(DomainError::NoActiveFrame)?;
        design.edit(field, value)
    }

    /// Apply a set of edits transactionally. If any value is invalid, none of
    /// the edits are committed to the working design.
    pub fn edit_many(&mut self, edits: &[(GeometryField, f64)]) -> Result<(), DomainError> {
        let current = self.current.as_ref().ok_or(DomainError::NoActiveFrame)?;
        let mut candidate = current.clone();
        for (field, value) in edits {
            candidate.edit(*field, *value)?;
        }
        self.current = Some(candidate);
        Ok(())
    }

    pub fn validate(&self) -> Result<ValidationReport, DomainError> {
        let design = self.current.as_ref().ok_or(DomainError::NoActiveFrame)?;

        let mut deviations = Vec::new();
        collect_deviation(
            &mut deviations,
            "stack",
            design.authority.stack_mm,
            design.working.stack_mm,
            "mm",
        );
        collect_deviation(
            &mut deviations,
            "reach",
            design.authority.reach_mm,
            design.working.reach_mm,
            "mm",
        );
        collect_deviation(
            &mut deviations,
            "head_tube_length",
            design.authority.head_tube_length_mm,
            design.working.head_tube_length_mm,
            "mm",
        );
        collect_deviation(
            &mut deviations,
            "seat_tube_angle",
            design.authority.seat_tube_angle_deg,
            design.working.seat_tube_angle_deg,
            "deg",
        );
        collect_deviation(
            &mut deviations,
            "head_tube_angle",
            design.authority.head_tube_angle_deg,
            design.working.head_tube_angle_deg,
            "deg",
        );
        collect_deviation(
            &mut deviations,
            "effective_top_tube",
            design.authority.effective_top_tube_mm,
            design.working.effective_top_tube_mm,
            "mm",
        );
        collect_deviation(
            &mut deviations,
            "chainstay",
            design.authority.chainstay_mm,
            design.working.chainstay_mm,
            "mm",
        );
        collect_deviation(
            &mut deviations,
            "bb_drop",
            design.authority.bb_drop_mm,
            design.working.bb_drop_mm,
            "mm",
        );

        let unresolved = vec![
            "wheelbase: final all-size release value unresolved".to_string(),
            "fork crown/blade surfaces and steering sweep: release closure pending".to_string(),
        ];
        let fork = fork_development_for(design.size);
        let candidates = vec![
            format!(
                "fork offset: {:.1} mm (candidate; physical steering/structural validation pending)",
                fork.offset_mm
            ),
            format!(
                "fork axle-to-crown CAD study: {:.1}-{:.1} mm (candidate; datum-derived direct A-C {:.1} mm)",
                fork.cad_study_min_mm, fork.cad_study_max_mm, fork.datum_derived_direct_ac_mm
            ),
            "E-K75 DT/HT junction +8.0 mm nominal (controlled development sensitivity +6 to +10 mm)".to_string(),
        ];

        Ok(ValidationReport {
            state: ValidationState::ModelValidNotReleaseReady,
            model_valid: true,
            release_ready: false,
            deviations,
            unresolved,
            candidates,
        })
    }
}

fn collect_deviation(
    out: &mut Vec<String>,
    name: &str,
    authority: f64,
    working: f64,
    unit: &str,
) {
    if authority != working {
        out.push(format!(
            "{name}: working {working:.3} {unit} vs authority {authority:.3} {unit}"
        ));
    }
}

#[derive(Debug, Clone, PartialEq)]
pub enum DomainError {
    InvalidSize(String),
    InvalidField(String),
    InvalidValue {
        field: GeometryField,
        value: f64,
        reason: &'static str,
    },
    NoActiveFrame,
    InvalidReferenceGeometry(String),
    InvalidState(String),
}

impl fmt::Display for DomainError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidSize(value) => write!(
                f,
                "invalid frame size '{value}'; expected XS, S, M, L, or XL"
            ),
            Self::InvalidField(value) => write!(f, "unknown geometry field '{value}'"),
            Self::InvalidValue { field, value, reason } => {
                write!(f, "invalid {} value {value}: {reason}", field.label())
            }
            Self::NoActiveFrame => f.write_str("no active VYNDI frame; run VY_NEW_<SIZE>"),
            Self::InvalidReferenceGeometry(message) => f.write_str(message),
            Self::InvalidState(message) => f.write_str(message),
        }
    }
}

impl std::error::Error for DomainError {}
