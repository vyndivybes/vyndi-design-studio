//! Pure VYNDI bicycle geometry domain engine.
//!
//! This crate deliberately has no dependency on OpenCADStudio. It owns the
//! frozen geometry authority, working-design overrides, and validation state.

use std::fmt;
use std::str::FromStr;

pub const GEOMETRY_AUTHORITY_REV: &str = "VEDM-301 Rev 5.3.8";
pub const TYRE_WIDTH_BASIS_MM: f64 = 35.0;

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
    Candidate,
    Unresolved,
    WorkingOverride,
}

#[derive(Debug, Clone, PartialEq)]
pub struct FrameGeometry {
    pub authority_revision: &'static str,
    pub status: AuthorityStatus,
    pub stack_mm: f64,
    pub reach_mm: f64,
    pub head_tube_length_mm: f64,
    pub seat_tube_angle_deg: f64,
    pub head_tube_angle_deg: f64,
    pub effective_top_tube_mm: f64,
    pub chainstay_mm: f64,
    pub bb_drop_mm: f64,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct CandidateDimension {
    pub value_mm: f64,
    pub status: AuthorityStatus,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct WheelEnvelope {
    pub tyre_width_basis_mm: f64,
    pub wheel_diameter_mm: Option<f64>,
    pub wheel_radius_mm: Option<f64>,
}

pub fn wheel_envelope() -> WheelEnvelope {
    WheelEnvelope {
        tyre_width_basis_mm: TYRE_WIDTH_BASIS_MM,
        wheel_diameter_mm: None,
        wheel_radius_mm: None,
    }
}

pub fn geometry_for(size: FrameSize) -> FrameGeometry {
    let (stack, reach, ht, sta, hta, ett, chainstay, bb_drop) = match size {
        FrameSize::Xs => (520.0, 365.0, 85.0, 74.5, 71.0, 518.0, 415.0, 75.0),
        FrameSize::S => (538.0, 376.0, 100.0, 74.0, 71.5, 532.0, 415.0, 75.0),
        FrameSize::M => (555.0, 388.0, 120.0, 73.7, 72.0, 548.0, 418.0, 75.0),
        FrameSize::L => (578.0, 398.0, 145.0, 73.3, 72.3, 563.0, 420.0, 75.0),
        FrameSize::Xl => (602.0, 408.0, 170.0, 73.0, 72.5, 578.0, 422.0, 75.0),
    };

    FrameGeometry {
        authority_revision: GEOMETRY_AUTHORITY_REV,
        status: AuthorityStatus::Frozen,
        stack_mm: stack,
        reach_mm: reach,
        head_tube_length_mm: ht,
        seat_tube_angle_deg: sta,
        head_tube_angle_deg: hta,
        effective_top_tube_mm: ett,
        chainstay_mm: chainstay,
        bb_drop_mm: bb_drop,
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
        wheel_radius_mm: None,
        segments,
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
        FrameMember {
            kind: FrameMemberKind::DownTube,
            start: reference.bb_center,
            end: reference.head_tube_bottom,
            status: GovernanceStatus::Governed,
        },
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

        self.working.status = AuthorityStatus::Frozen;
        if self.working != self.authority {
            self.working.status = AuthorityStatus::WorkingOverride;
        }
        Ok(())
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
            "wheelbase: unresolved in current authority".to_string(),
            "fork axle-to-crown: unresolved in current authority".to_string(),
        ];
        let fork_offset = fork_offset_for(design.size);
        let candidates = vec![format!(
            "fork offset: {:.1} mm (candidate; physical steering/structural validation pending)",
            fork_offset.value_mm
        )];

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
        }
    }
}

impl std::error::Error for DomainError {}
