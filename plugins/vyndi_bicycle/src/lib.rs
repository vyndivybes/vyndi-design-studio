//! VYNDI bicycle engineering add-on for OpenCADStudio.
//!
//! OpenCADStudio remains the CAD host. Bicycle authority, working geometry,
//! validation and later frame-generation behavior stay in VYNDI-owned layers.

mod persistence;

use std::str::FromStr;
use std::sync::Mutex;

use ocs_plugin_api::host::{codec, BuiltinPlugin, EntityType, Handle, HostApi, LayerConfig};
use ocs_plugin_api::manifest::{ApiVersion, PluginManifest};
use ocs_plugin_api::ribbon::{
    CadModule, IconKind, ModuleEvent, RibbonGroup, RibbonItem, ToolDef,
};
use vyndi_cae_engine::{ek75_hotspot_registry, ek75_m_down_tube_laminate, toray_supplier_reference_cards, AnalysisCase, AnalysisRequest, LoadCaseKind};
use vyndi_geometry_engine::{
    fork_offset_for, frame_centerline_study, geometry_for, k75_profile_points, reference_skeleton,
    wheel_envelope, DomainError, FrameGeometry, FrameSession, FrameSize, FrameStateRecord, GeometryField,
    ACTIVE_DEVELOPMENT_REV, FROZEN_GEOMETRY_BASELINE_REV, GEOMETRY_AUTHORITY_REV,
};

static MANIFEST: PluginManifest = PluginManifest {
    id: "com.vayushastr.vyndi.bicycle",
    name: "VYNDI Bicycle Design",
    version: "0.6.0",
    description: "Bicycle-specific engineering workflows for VYNDI Design Studio.",
    api_version: ApiVersion::CURRENT,
    ribbon_order: 70,
    xdata_apps: &["VYNDI_FRAME"],
    command_prefixes: &["VY_"],
};

/// Public contract accessor used by qualification tests and tooling.
pub fn plugin_manifest() -> &'static PluginManifest {
    &MANIFEST
}

/// VYNDI bicycle ribbon module.
pub struct VyndiModule;

impl CadModule for VyndiModule {
    fn id(&self) -> &'static str {
        "vyndi_bicycle"
    }

    fn title(&self) -> &'static str {
        "VYNDI Bicycle"
    }

    fn ribbon_groups(&self) -> &[RibbonGroup] {
        static GROUPS: std::sync::OnceLock<Vec<RibbonGroup>> = std::sync::OnceLock::new();

        GROUPS.get_or_init(|| {
            vec![
                RibbonGroup {
                    title: "Frame",
                    tools: vec![
                        size_tool("VY_NEW_XS", "New XS", "XS", "VY_NEW_XS"),
                        size_tool("VY_NEW_S", "New S", "S", "VY_NEW_S"),
                        size_tool("VY_NEW_M", "New M", "M", "VY_NEW_M"),
                        size_tool("VY_NEW_L", "New L", "L", "VY_NEW_L"),
                        size_tool("VY_NEW_XL", "New XL", "XL", "VY_NEW_XL"),
                        RibbonItem::LargeTool(ToolDef {
                            id: "VY_GEOMETRY",
                            label: "Geometry",
                            icon: IconKind::Glyph("G"),
                            event: ModuleEvent::Command("VY_GEOMETRY".to_string()),
                        }),
                        RibbonItem::LargeTool(ToolDef {
                            id: "VY_DRAW_REF",
                            label: "Draw Ref",
                            icon: IconKind::Glyph("R"),
                            event: ModuleEvent::Command("VY_DRAW_REF".to_string()),
                        }),
                        RibbonItem::LargeTool(ToolDef {
                            id: "VY_DRAW_K75",
                            label: "K75 Section",
                            icon: IconKind::Glyph("K"),
                            event: ModuleEvent::Command("VY_DRAW_K75".to_string()),
                        }),
                        RibbonItem::LargeTool(ToolDef {
                            id: "VY_DRAW_FRAME",
                            label: "Draw Frame",
                            icon: IconKind::Glyph("F"),
                            event: ModuleEvent::Command("VY_DRAW_FRAME".to_string()),
                        }),
                        RibbonItem::LargeTool(ToolDef {
                            id: "VY_LOAD_STATE",
                            label: "Load State",
                            icon: IconKind::Glyph("L"),
                            event: ModuleEvent::Command("VY_LOAD_STATE".to_string()),
                        }),
                        RibbonItem::LargeTool(ToolDef {
                            id: "VY_REGEN",
                            label: "Regenerate",
                            icon: IconKind::Glyph("R"),
                            event: ModuleEvent::Command("VY_REGEN".to_string()),
                        }),
                        RibbonItem::LargeTool(ToolDef {
                            id: "VY_BREP_STATUS",
                            label: "3D Gate",
                            icon: IconKind::Glyph("3"),
                            event: ModuleEvent::Command("VY_BREP_STATUS".to_string()),
                        }),
                    ],
                },
                RibbonGroup {
                    title: "CAE / FEA",
                    tools: vec![
                        RibbonItem::LargeTool(ToolDef {
                            id: "VY_CAE_STATUS",
                            label: "CAE Status",
                            icon: IconKind::Glyph("A"),
                            event: ModuleEvent::Command("VY_CAE_STATUS".to_string()),
                        }),
                        RibbonItem::LargeTool(ToolDef {
                            id: "VY_MATERIAL_STATUS",
                            label: "Materials",
                            icon: IconKind::Glyph("M"),
                            event: ModuleEvent::Command("VY_MATERIAL_STATUS".to_string()),
                        }),
                        RibbonItem::LargeTool(ToolDef {
                            id: "VY_FEA_CASES",
                            label: "FEA Cases",
                            icon: IconKind::Glyph("L"),
                            event: ModuleEvent::Command("VY_FEA_CASES".to_string()),
                        }),
                        RibbonItem::LargeTool(ToolDef {
                            id: "VY_CAE_VALIDATE",
                            label: "CAE Validate",
                            icon: IconKind::Glyph("Q"),
                            event: ModuleEvent::Command("VY_CAE_VALIDATE".to_string()),
                        }),
                        RibbonItem::LargeTool(ToolDef {
                            id: "VY_FAILURE_CRITERIA",
                            label: "Failure",
                            icon: IconKind::Glyph("F"),
                            event: ModuleEvent::Command("VY_FAILURE_CRITERIA".to_string()),
                        }),
                        RibbonItem::LargeTool(ToolDef {
                            id: "VY_CAE_PIPELINE",
                            label: "CAE Pipeline",
                            icon: IconKind::Glyph("P"),
                            event: ModuleEvent::Command("VY_CAE_PIPELINE".to_string()),
                        }),
                        RibbonItem::LargeTool(ToolDef {
                            id: "VY_LAMINATE_STATUS",
                            label: "Laminate",
                            icon: IconKind::Glyph("L"),
                            event: ModuleEvent::Command("VY_LAMINATE_STATUS".to_string()),
                        }),
                        RibbonItem::LargeTool(ToolDef {
                            id: "VY_MESH_STATUS",
                            label: "Mesh",
                            icon: IconKind::Glyph("H"),
                            event: ModuleEvent::Command("VY_MESH_STATUS".to_string()),
                        }),
                        RibbonItem::LargeTool(ToolDef {
                            id: "VY_SOLVER_STATUS",
                            label: "Solver",
                            icon: IconKind::Glyph("S"),
                            event: ModuleEvent::Command("VY_SOLVER_STATUS".to_string()),
                        }),
                    ],
                },
                RibbonGroup {
                    title: "Validation",
                    tools: vec![
                        RibbonItem::LargeTool(ToolDef {
                            id: "VY_WHEEL_ENVELOPE",
                            label: "Wheel Envelope",
                            icon: IconKind::Glyph("O"),
                            event: ModuleEvent::Command("VY_WHEEL_ENVELOPE".to_string()),
                        }),
                        RibbonItem::LargeTool(ToolDef {
                            id: "VY_CLEARANCE_CHECK",
                            label: "Clearance",
                            icon: IconKind::Glyph("C"),
                            event: ModuleEvent::Command("VY_CLEARANCE_CHECK".to_string()),
                        }),
                        RibbonItem::LargeTool(ToolDef {
                            id: "VY_FRAME_VALIDATE",
                            label: "Validate",
                            icon: IconKind::Glyph("✓"),
                            event: ModuleEvent::Command("VY_FRAME_VALIDATE".to_string()),
                        }),
                    ],
                },
                RibbonGroup {
                    title: "System",
                    tools: vec![RibbonItem::LargeTool(ToolDef {
                        id: "VY_STATUS",
                        label: "Status",
                        icon: IconKind::Glyph("V"),
                        event: ModuleEvent::Command("VY_STATUS".to_string()),
                    })],
                },
            ]
        })
    }
}

fn size_tool(
    id: &'static str,
    label: &'static str,
    glyph: &'static str,
    command: &'static str,
) -> RibbonItem {
    RibbonItem::LabeledTool(ToolDef {
        id,
        label,
        icon: IconKind::Glyph(glyph),
        event: ModuleEvent::Command(command.to_string()),
    })
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CommandLevel {
    Info,
    Output,
    Error,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CommandReply {
    pub level: CommandLevel,
    pub message: String,
}

impl CommandReply {
    fn info(message: impl Into<String>) -> Self {
        Self {
            level: CommandLevel::Info,
            message: message.into(),
        }
    }

    fn output(message: impl Into<String>) -> Self {
        Self {
            level: CommandLevel::Output,
            message: message.into(),
        }
    }

    fn error(message: impl Into<String>) -> Self {
        Self {
            level: CommandLevel::Error,
            message: message.into(),
        }
    }
}

/// Execute one solver-neutral CAE/FEA inspection command.
///
/// CAE commands intentionally report blocked readiness until governed material,
/// laminate, mesh, load and boundary-condition inputs are supplied.
pub fn execute_cae_command(cmd: &str, geometry_revision: &str) -> Option<CommandReply> {
    let name = cmd.trim().to_ascii_uppercase();

    let reply = match name.as_str() {
        "VY_CAE_STATUS" => {
            let cards = toray_supplier_reference_cards();
            let material = cards
                .iter()
                .find(|card| card.identity.designation == "T700S")
                .expect("built-in T700S supplier-reference card");
            let readiness = material.solver_readiness();
            CommandReply::info(format!(
                "CAE foundation ready | NOT_SOLVER_READY | geometry={} | material=T700S:SUPPLIER_REFERENCE known={} missing={} reference_only={} | laminate=UNDEFINED | mesh=UNDEFINED | loads=PENDING_AUTHORITY | boundary_conditions=PENDING_AUTHORITY | solver=UNSELECTED",
                geometry_revision,
                material.properties().len(),
                readiness.missing.len(),
                readiness.reference_only.len()
            ))
        }
        "VY_FEA_CASES" => {
            let cases = AnalysisCase::standard_registry()
                .into_iter()
                .map(|case| format!("{}:PENDING_AUTHORITY", case.id))
                .collect::<Vec<_>>()
                .join(" | ");
            CommandReply::output(format!("FEA case registry | {cases}"))
        }
        "VY_CAE_VALIDATE" => {
            let request = AnalysisRequest::new(geometry_revision, LoadCaseKind::HeadTubeBraking);
            let readiness = request.solver_readiness();
            CommandReply::info(format!(
                "NOT_SOLVER_READY | blockers=[{}] | no solver execution permitted",
                readiness.missing.join("; ")
            ))
        }
        "VY_FAILURE_CRITERIA" => CommandReply::output(
            "Composite failure criteria available | Tsai-Wu | Hashin | Max Stress | criterion execution requires qualified material allowables and solver results"
        ),
        "VY_CAE_PIPELINE" => CommandReply::output(
            "CAE pipeline | GEOMETRY=E-K75_ACTIVE_DEVELOPMENT | MATERIAL=WORKING_COMPLETE_RELEASE_BLOCKED | LAMINATE=M_DT_SEED_DEFINED | MESH=CONVERGENCE_OPEN | LOAD_BC=PENDING_AUTHORITY | SOLVER=CALCULIX_ADAPTER_READY_RUN_BLOCKED | FAILURE=Tsai-Wu+Hashin+MaxStress | EVIDENCE=REQUIRED | RELEASE=BLOCKED"
        ),
        "VY_LAMINATE_STATUS" => {
            match ek75_m_down_tube_laminate() {
                Ok(laminate) => CommandReply::output(format!(
                    "E-K75 laminate status | M_DT | {} plies | total={:.3} mm | full_wrap={:.3} mm | DT-P6=PARTIAL_SPAN | K75_R5_R6=INACTIVE | same-seed K70/K75/K80 comparison | DEVELOPMENT_ONLY",
                    laminate.plies.len(),
                    laminate.total_thickness_mm(),
                    laminate.full_wrap_thickness_mm()
                )),
                Err(error) => CommandReply::error(format!("laminate definition invalid: {error}")),
            }
        }
        "VY_MESH_STATUS" => {
            let hotspots = ek75_hotspot_registry()
                .into_iter()
                .map(|region| region.id)
                .collect::<Vec<_>>()
                .join(",");
            CommandReply::output(format!(
                "Mesh status | M_SHELL_FEA=OPEN | CONVERGENCE=OPEN | TARGET_SIZE=USER_GOVERNED | refinement_ratio=1.00/0.75/0.50 | hotspots=[{hotspots}] | no release mesh hash yet"
            ))
        }
        "VY_SOLVER_STATUS" => CommandReply::info(
            "Solver status | CalculiX=ADAPTER_READY | composite S8R deck + named ply orientations supported | RUN_BLOCKED until governed mesh, laminate orientation mapping, loads and boundary conditions exist | executable not invoked automatically"
        ),        "VY_MATERIAL_STATUS" => {
            let cards = toray_supplier_reference_cards();
            let summary = cards
                .iter()
                .map(|card| {
                    let readiness = card.solver_readiness();
                    format!(
                        "{}:SUPPLIER_REFERENCE:known={}:missing={}:reference_only={}:NOT_SOLVER_READY",
                        card.identity.designation,
                        card.properties().len(),
                        readiness.missing.len(),
                        readiness.reference_only.len()
                    )
                })
                .collect::<Vec<_>>()
                .join(" | ");
            CommandReply::output(format!("Toray material reference cards | {summary}"))
        }

        _ if name.starts_with("VY_CAE_") || name.starts_with("VY_FEA_") || name == "VY_FAILURE_CRITERIA" || name == "VY_MATERIAL_STATUS" || name == "VY_LAMINATE_STATUS" || name == "VY_MESH_STATUS" || name == "VY_SOLVER_STATUS" => {
            CommandReply::error(format!("unknown VYNDI CAE command '{}'", cmd.trim()))
        }
        _ => return None,
    };
    Some(reply)
}

/// Execute one VYNDI command against the per-plugin working frame session.
///
/// Returns `None` for commands outside the VYNDI namespace so OpenCADStudio
/// can continue routing them normally.
pub fn execute_vyndi_command(session: &mut FrameSession, cmd: &str) -> Option<CommandReply> {
    let tokens: Vec<&str> = cmd.split_whitespace().collect();
    let Some(raw_name) = tokens.first() else {
        return None;
    };
    let name = raw_name.to_ascii_uppercase();

    let alias_size = match name.as_str() {
        "VY_NEW_XS" => Some(FrameSize::Xs),
        "VY_NEW_S" => Some(FrameSize::S),
        "VY_NEW_M" => Some(FrameSize::M),
        "VY_NEW_L" => Some(FrameSize::L),
        "VY_NEW_XL" => Some(FrameSize::Xl),
        _ => None,
    };
    if let Some(size) = alias_size {
        if tokens.len() != 1 {
            return Some(CommandReply::error(format!("usage: {name}")));
        }
        let design = session.new_frame(size);
        return Some(CommandReply::output(format!(
            "New VYNDI {} working frame created on active development authority {} (fit baseline {}) | {}",
            size,
            GEOMETRY_AUTHORITY_REV,
            FROZEN_GEOMETRY_BASELINE_REV,
            format_geometry(&design.working)
        )));
    }

    let reply = match name.as_str() {
        "VY_BREP_STATUS" => CommandReply::info(
            "3D/BRep gate | K75_PROFILE=DEFINED | DT_AXIS=DEFINED | DT_HT_RAISE=8.0mm_CONTROLLED | SECTION_ORIGIN=OPEN | G1_G2_NODE_LOFT=OPEN | EXACT_BREP_CLEARANCE=OPEN | MONOCOQUE_3D=BLOCKED | development STEP/BRep remains external evidence, not runtime authority"
        ),
        "VY_STATUS" => {
            if tokens.len() != 1 {
                CommandReply::error("usage: VY_STATUS")
            } else if let Some(design) = session.current() {
                CommandReply::info(format!(
                    "VYNDI Bicycle Design ready | active_development={} | frozen_fit_baseline={} | active_size={} | working_status={}",
                    ACTIVE_DEVELOPMENT_REV,
                    FROZEN_GEOMETRY_BASELINE_REV,
                    design.size,
                    if design.is_modified() { "MODIFIED" } else { "E-K75_BASELINE" }
                ))
            } else {
                CommandReply::info(format!(
                    "VYNDI Bicycle Design ready | active_development={} | frozen_fit_baseline={} | active_frame=NONE",
                    ACTIVE_DEVELOPMENT_REV,
                    FROZEN_GEOMETRY_BASELINE_REV
                ))
            }
        }
        "VY_FRAME_NEW" => {
            if tokens.len() != 2 {
                CommandReply::error("usage: VY_FRAME_NEW <XS|S|M|L|XL>")
            } else {
                match FrameSize::from_str(tokens[1]) {
                    Ok(size) => {
                        let design = session.new_frame(size);
                        CommandReply::output(format!(
                            "New VYNDI {} working frame created on active development authority {} (fit baseline {}) | {}",
                            size,
                            GEOMETRY_AUTHORITY_REV,
                            FROZEN_GEOMETRY_BASELINE_REV,
                            format_geometry(&design.working)
                        ))
                    }
                    Err(error) => CommandReply::error(error.to_string()),
                }
            }
        }
        "VY_FRAME_EDIT" => {
            if tokens.len() < 2 {
                CommandReply::error(
                    "usage: VY_FRAME_EDIT FIELD=VALUE [FIELD=VALUE ...] | fields: STACK REACH HT STA HTA ETT CS BB_DROP",
                )
            } else {
                let mut edits = Vec::with_capacity(tokens.len() - 1);
                let mut parse_error = None;
                for assignment in &tokens[1..] {
                    let Some((field_text, value_text)) = assignment.split_once('=') else {
                        parse_error = Some(format!(
                            "invalid assignment '{assignment}'; expected FIELD=VALUE"
                        ));
                        break;
                    };
                    let field = match GeometryField::from_str(field_text) {
                        Ok(field) => field,
                        Err(error) => {
                            parse_error = Some(error.to_string());
                            break;
                        }
                    };
                    let value = match value_text.parse::<f64>() {
                        Ok(value) => value,
                        Err(_) => {
                            parse_error = Some(format!(
                                "invalid numeric value '{value_text}' for {}",
                                field.label()
                            ));
                            break;
                        }
                    };
                    edits.push((field, value));
                }

                if let Some(error) = parse_error {
                    CommandReply::error(error)
                } else {
                    match session.edit_many(&edits) {
                        Ok(()) => {
                            let design = session.current().expect("edit requires active frame");
                            CommandReply::output(format!(
                                "Working {} geometry updated; frozen authority unchanged | {}",
                                design.size,
                                format_geometry(&design.working)
                            ))
                        }
                        Err(error) => CommandReply::error(error.to_string()),
                    }
                }
            }
        }
        "VY_GEOMETRY" => {
            if tokens.len() > 2 {
                CommandReply::error("usage: VY_GEOMETRY [XS|S|M|L|XL]")
            } else if tokens.len() == 2 {
                match FrameSize::from_str(tokens[1]) {
                    Ok(size) => CommandReply::output(format_authority_geometry(size)),
                    Err(error) => CommandReply::error(error.to_string()),
                }
            } else {
                match session.current() {
                    Some(design) => CommandReply::output(format!(
                        "VYNDI {} working geometry | authority={} | working_status={} | {} | fork_offset={:.1} mm CANDIDATE",
                        design.size,
                        GEOMETRY_AUTHORITY_REV,
                        if design.is_modified() { "MODIFIED" } else { "E-K75_BASELINE" },
                        format_geometry(&design.working),
                        fork_offset_for(design.size).value_mm
                    )),
                    None => CommandReply::error(
                        "no active VYNDI frame; run VY_FRAME_NEW <SIZE> or VY_GEOMETRY <SIZE>",
                    ),
                }
            }
        }
        "VY_WHEEL_ENVELOPE" => {
            if tokens.len() != 1 {
                CommandReply::error("usage: VY_WHEEL_ENVELOPE")
            } else {
                let envelope = wheel_envelope();
                CommandReply::output(format!(
                    "Wheel envelope development input | market_tyre_basis={:.1} mm | CAD_width={:.1} mm | radius={:.1} mm | diameter={:.1} mm | status=CANDIDATE",
                    envelope.tyre_width_basis_mm,
                    envelope.cad_envelope_width_mm.unwrap_or_default(),
                    envelope.wheel_radius_mm.unwrap_or_default(),
                    envelope.wheel_diameter_mm.unwrap_or_default()
                ))
            }
        }
        "VY_CLEARANCE_CHECK" => {
            if tokens.len() != 1 {
                CommandReply::error("usage: VY_CLEARANCE_CHECK")
            } else if let Some(design) = session.current() {
                let envelope = wheel_envelope();
                CommandReply::info(format!(
                    "PENDING_BREP_AND_DEFORMED_CLEARANCE | size={} | tyre_basis={:.1} mm | CAD_envelope_width={:.1} mm | radius={:.1} mm | static/deformed clearance PASS is not asserted until exact BRep interference and FEA-deformed clearance are evaluated",
                    design.size,
                    envelope.tyre_width_basis_mm,
                    envelope.cad_envelope_width_mm.unwrap_or_default(),
                    envelope.wheel_radius_mm.unwrap_or_default()
                ))
            } else {
                CommandReply::error("no active VYNDI frame; run VY_FRAME_NEW <SIZE>")
            }
        }
        "VY_FRAME_VALIDATE" => {
            if tokens.len() != 1 {
                CommandReply::error("usage: VY_FRAME_VALIDATE")
            } else {
                match session.validate() {
                    Ok(report) => {
                        let deviations = if report.deviations.is_empty() {
                            "none".to_string()
                        } else {
                            report.deviations.join("; ")
                        };
                        CommandReply::info(format!(
                            "MODEL_VALID | NOT_RELEASE_READY | deviations=[{}] | unresolved=[{}] | candidates=[{}]",
                            deviations,
                            report.unresolved.join("; "),
                            report.candidates.join("; ")
                        ))
                    }
                    Err(error) => CommandReply::error(error.to_string()),
                }
            }
        }
        _ if name.starts_with("VY_") => {
            CommandReply::error(format!("unknown VYNDI command '{raw_name}'"))
        }
        _ => return None,
    };

    Some(reply)
}

fn format_authority_geometry(size: FrameSize) -> String {
    let geometry = geometry_for(size);
    let offset = fork_offset_for(size);
    format!(
        "VYNDI {} E-K75 development geometry | active_authority={} | frozen_fit_baseline={} | {} | fork_offset={:.1} mm CANDIDATE",
        size,
        GEOMETRY_AUTHORITY_REV,
        FROZEN_GEOMETRY_BASELINE_REV,
        format_geometry(&geometry),
        offset.value_mm
    )
}

fn format_geometry(g: &FrameGeometry) -> String {
    format!(
        "stack={:.1} mm | reach={:.1} mm | HT={:.1} mm | ST={:.1} mm | STA={:.1} deg | HTA={:.1} deg | ETT={:.1} mm | CS={:.1} mm | BB_drop={:.1} mm | DSS_drop={:.1} mm",
        g.stack_mm,
        g.reach_mm,
        g.head_tube_length_mm,
        g.seat_tube_length_mm,
        g.seat_tube_angle_deg,
        g.head_tube_angle_deg,
        g.effective_top_tube_mm,
        g.chainstay_mm,
        g.bb_drop_mm,
        g.dss_seatstay_drop_mm
    )
}


/// Convert the true K75 Kammtail section to ordinary host LINE commands.
pub fn k75_preview_line_commands(samples_per_side: usize) -> Result<Vec<String>, DomainError> {
    let points = k75_profile_points(samples_per_side)?;
    Ok(points
        .windows(2)
        .map(|pair| {
            format!(
                "LINE {:.6},{:.6} {:.6},{:.6}",
                pair[0][0], pair[0][1], pair[1][0], pair[1][1]
            )
        })
        .collect())
}

/// Convert the pure reference skeleton into ordinary OpenCADStudio LINE commands.
pub fn reference_line_commands(g: &FrameGeometry) -> Result<Vec<String>, DomainError> {
    let skeleton = reference_skeleton(g)?;
    Ok(skeleton
        .segments
        .into_iter()
        .map(|segment| {
            format!(
                "LINE {:.6},{:.6} {:.6},{:.6}",
                segment.start[0],
                segment.start[1],
                segment.end[0],
                segment.end[1]
            )
        })
        .collect())
}


/// Convert the governed frame-centerline study into ordinary host LINE commands.
pub fn frame_line_commands(g: &FrameGeometry) -> Result<Vec<String>, DomainError> {
    let study = frame_centerline_study(g)?;
    Ok(study
        .members
        .into_iter()
        .map(|member| {
            format!(
                "LINE {:.6},{:.6} {:.6},{:.6}",
                member.start[0],
                member.start[1],
                member.end[0],
                member.end[1]
            )
        })
        .collect())
}

pub fn native_line_entities_from_commands(
    commands: &[String],
    layer: &str,
) -> Result<Vec<EntityType>, String> {
    if layer.trim().is_empty() {
        return Err("layer name cannot be empty".to_string());
    }

    commands
        .iter()
        .map(|command| {
            let mut tokens = command.split_whitespace();
            let Some(kind) = tokens.next() else {
                return Err("empty geometry command".to_string());
            };
            if !kind.eq_ignore_ascii_case("LINE") {
                return Err(format!("unsupported generated entity command '{kind}'"));
            }
            let Some(start_text) = tokens.next() else {
                return Err(format!("malformed LINE command '{command}'"));
            };
            let Some(end_text) = tokens.next() else {
                return Err(format!("malformed LINE command '{command}'"));
            };
            if tokens.next().is_some() {
                return Err(format!("malformed LINE command '{command}'"));
            }

            let parse_point = |text: &str| -> Result<[f64; 3], String> {
                let values = text
                    .split(',')
                    .map(str::trim)
                    .map(|value| {
                        value
                            .parse::<f64>()
                            .map_err(|_| format!("invalid coordinate '{value}'"))
                    })
                    .collect::<Result<Vec<_>, _>>()?;
                let point = match values.as_slice() {
                    [x, y] => [*x, *y, 0.0],
                    [x, y, z] => [*x, *y, *z],
                    _ => return Err(format!("invalid point '{text}'")),
                };
                if point.iter().any(|value| !value.is_finite()) {
                    return Err(format!("non-finite point '{text}'"));
                }
                Ok(point)
            };

            let start = parse_point(start_text)?;
            let end = parse_point(end_text)?;
            let mut line = codec::Line::from_points(
                codec::types::Vector3::new(start[0], start[1], start[2]),
                codec::types::Vector3::new(end[0], end[1], end[2]),
            );
            line.common.layer = layer.to_string();
            Ok(EntityType::Line(line))
        })
        .collect()
}

fn run_lines_on_layer(
    host: &mut dyn HostApi,
    layer: &str,
    commands: Vec<String>,
) -> Result<Vec<Handle>, String> {
    let _ = host.add_layer(LayerConfig {
        name: layer.to_string(),
        description: Some("VYNDI generated engineering geometry".to_string()),
        ..Default::default()
    });

    let entities = native_line_entities_from_commands(&commands, layer)?;
    host.push_undo("VYNDI generated geometry");
    let handles = host.add_entities(entities);
    if handles.is_empty() || handles.iter().any(|handle| handle.is_null()) {
        return Err("host refused one or more native VYNDI line entities".to_string());
    }
    host.set_dirty();
    Ok(handles)
}

fn draw_persisted_frame(
    host: &mut dyn HostApi,
    size: FrameSize,
    geometry: &FrameGeometry,
    state: &FrameStateRecord,
) -> Result<(Vec<Handle>, f64), String> {
    let study = frame_centerline_study(geometry).map_err(|e| e.to_string())?;
    let commands = frame_line_commands(geometry).map_err(|e| e.to_string())?;
    let handles = run_lines_on_layer(host, "VYNDI_FRAME_CENTERLINE", commands)?;

    if let Err(error) = persistence::write_frame_state(host, &handles, state) {
        for handle in &handles {
            let _ = host.remove_entity(*handle);
        }
        return Err(error);
    }

    host.push_output(&format!(
        "VYNDI {size} E-K75 frame-centerline study created | entities={} | state_hash={} | ETT/STA closure residual={:.3} mm | DSS+ drop={:.1} mm governed | seatstay surface definition still pending | fork/front-end=CANDIDATE",
        handles.len(),
        state.hash,
        study.ett_sta_closure_residual_mm,
        geometry.dss_seatstay_drop_mm
    ));
    Ok((handles, study.ett_sta_closure_residual_mm))
}

#[derive(Debug, Default)]
struct VyndiPlugin {
    session: Mutex<FrameSession>,
}

impl BuiltinPlugin for VyndiPlugin {
    fn manifest(&self) -> &'static PluginManifest {
        plugin_manifest()
    }

    fn ribbon(&self) -> Box<dyn CadModule> {
        Box::new(VyndiModule)
    }

    fn dispatch(&self, host: &mut dyn HostApi, cmd: &str) -> bool {
        if let Some(reply) = execute_cae_command(cmd, GEOMETRY_AUTHORITY_REV) {
            match reply.level {
                CommandLevel::Info => host.push_info(&reply.message),
                CommandLevel::Output => host.push_output(&reply.message),
                CommandLevel::Error => host.push_error(&reply.message),
            }
            return true;
        }

        if cmd.trim().eq_ignore_ascii_case("VY_DRAW_K75") {
            let commands = match k75_preview_line_commands(48) {
                Ok(commands) => commands,
                Err(error) => {
                    host.push_error(&format!("VYNDI K75 section preview refused: {error}"));
                    return true;
                }
            };
            match run_lines_on_layer(host, "VYNDI_K75_SECTION", commands) {
                Ok(handles) => {
                    host.push_output(&format!(
                        "True K75 section preview created | entities={} | chord=62.0 mm | lateral_thickness=17.7 mm | lambda=0.75 | section placement relative to DT centreline remains OPEN",
                        handles.len()
                    ));
                }
                Err(error) => host.push_error(&format!("VYNDI K75 section preview failed: {error}")),
            }
            return true;
        }

        if cmd.trim().eq_ignore_ascii_case("VY_LOAD_STATE") {
            let state = match persistence::read_frame_state(host) {
                Ok((state, _)) => state,
                Err(error) => {
                    host.push_error(&format!("VYNDI state load failed: {error}"));
                    return true;
                }
            };
            let mut session = match self.session.lock() {
                Ok(session) => session,
                Err(_) => {
                    host.push_error("VYNDI geometry session lock failed");
                    return true;
                }
            };
            match session.restore_state(&state) {
                Ok(design) => host.push_output(&format!(
                    "VYNDI persisted state loaded | size={} | authority={} | hash={} | {}",
                    design.size,
                    state.authority_revision,
                    state.hash,
                    format_geometry(&design.working)
                )),
                Err(error) => host.push_error(&format!("VYNDI state load refused: {error}")),
            }
            return true;
        }

        if cmd.trim().eq_ignore_ascii_case("VY_REGEN") {
            let (state, old_handles) = match persistence::read_frame_state(host) {
                Ok(value) => value,
                Err(error) => {
                    host.push_error(&format!("VYNDI regeneration refused: {error}"));
                    return true;
                }
            };

            let (size, geometry, new_state) = {
                let mut session = match self.session.lock() {
                    Ok(session) => session,
                    Err(_) => {
                        host.push_error("VYNDI geometry session lock failed");
                        return true;
                    }
                };

                if session.current().is_none() {
                    if let Err(error) = session.restore_state(&state) {
                        host.push_error(&format!("VYNDI regeneration refused: {error}"));
                        return true;
                    }
                }

                let design = session.current().expect("active or restored frame");
                (
                    design.size,
                    design.working.clone(),
                    FrameStateRecord::from_design(design),
                )
            };

            let (new_handles, _) = match draw_persisted_frame(host, size, &geometry, &new_state) {
                Ok(value) => value,
                Err(error) => {
                    host.push_error(&format!("VYNDI regeneration failed before replacing prior geometry: {error}"));
                    return true;
                }
            };

            let mut removed = 0usize;
            for handle in old_handles {
                if !new_handles.contains(&handle) && host.remove_entity(handle) {
                    removed += 1;
                }
            }
            host.push_info(&format!(
                "VYNDI regeneration complete | replaced_entities={removed} | new_entities={} | state_hash={}",
                new_handles.len(),
                new_state.hash
            ));
            return true;
        }

        if cmd.trim().eq_ignore_ascii_case("VY_DRAW_FRAME") {
            let (size, geometry, state) = {
                let session = match self.session.lock() {
                    Ok(session) => session,
                    Err(_) => {
                        host.push_error("VYNDI geometry session lock failed");
                        return true;
                    }
                };
                let Some(design) = session.current() else {
                    host.push_error("no active VYNDI frame; run VY_NEW_XS, VY_NEW_S, VY_NEW_M, VY_NEW_L, or VY_NEW_XL");
                    return true;
                };
                (
                    design.size,
                    design.working.clone(),
                    FrameStateRecord::from_design(design),
                )
            };

            if let Err(error) = draw_persisted_frame(host, size, &geometry, &state) {
                host.push_error(&format!("VYNDI frame-centerline generation failed: {error}"));
            }
            return true;
        }

        if cmd.trim().eq_ignore_ascii_case("VY_DRAW_REF") {
            let (size, geometry) = {
                let session = match self.session.lock() {
                    Ok(session) => session,
                    Err(_) => {
                        host.push_error("VYNDI geometry session lock failed");
                        return true;
                    }
                };
                let Some(design) = session.current() else {
                    host.push_error("no active VYNDI frame; run VY_NEW_XS, VY_NEW_S, VY_NEW_M, VY_NEW_L, or VY_NEW_XL");
                    return true;
                };
                (design.size, design.working.clone())
            };

            let commands = match reference_line_commands(&geometry) {
                Ok(commands) => commands,
                Err(error) => {
                    host.push_error(&format!("VYNDI reference generation refused: {error}"));
                    return true;
                }
            };

            match run_lines_on_layer(host, "VYNDI_REFERENCE", commands) {
                Ok(created) => {
                    let _ = host.run_command(CommandRequest::Run {
                        line: "ZOOM E".to_string(),
                    });
                    host.push_output(&format!(
                        "VYNDI {size} CAD reference skeleton created | entities={} | layer=VYNDI_REFERENCE | tyre_radius=344.7 mm CANDIDATE | front_axle all-size release geometry pending",
                        created.len()
                    ));
                }
                Err(error) => {
                    host.push_error(&format!("VYNDI reference generation failed: {error}"));
                }
            }
            return true;
        }

        let mut session = match self.session.lock() {
            Ok(session) => session,
            Err(_) => {
                if cmd.trim().to_ascii_uppercase().starts_with("VY_") {
                    host.push_error("VYNDI geometry session lock failed");
                    return true;
                }
                return false;
            }
        };

        let Some(reply) = execute_vyndi_command(&mut session, cmd) else {
            return false;
        };

        match reply.level {
            CommandLevel::Info => host.push_info(&reply.message),
            CommandLevel::Output => host.push_output(&reply.message),
            CommandLevel::Error => host.push_error(&reply.message),
        }
        true
    }
}

ocs_plugin_api::export_plugin!(VyndiPlugin::default());
