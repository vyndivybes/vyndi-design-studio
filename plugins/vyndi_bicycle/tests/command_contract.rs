use vyndi_bicycle::{execute_vyndi_command, CommandLevel};
use vyndi_geometry_engine::{FrameSession, FrameSize, ACTIVE_DEVELOPMENT_REV};

#[test]
fn frame_new_requires_explicit_size_and_selects_it() {
    let mut session = FrameSession::default();

    let missing = execute_vyndi_command(&mut session, "VY_FRAME_NEW").unwrap();
    assert_eq!(missing.level, CommandLevel::Error);
    assert!(session.current().is_none());

    let created = execute_vyndi_command(&mut session, "VY_FRAME_NEW M").unwrap();
    assert_eq!(created.level, CommandLevel::Output);
    assert_eq!(session.current().unwrap().size, FrameSize::M);
    assert!(created.message.contains(ACTIVE_DEVELOPMENT_REV));
    assert!(created.message.contains("Rev 5.3.8"));
}

#[test]
fn frame_edit_is_atomic_when_any_assignment_is_invalid() {
    let mut session = FrameSession::default();
    execute_vyndi_command(&mut session, "VY_FRAME_NEW M").unwrap();

    let reply =
        execute_vyndi_command(&mut session, "VY_FRAME_EDIT STACK=560 REACH=-1").unwrap();

    assert_eq!(reply.level, CommandLevel::Error);
    let design = session.current().unwrap();
    assert_eq!(design.working.stack_mm, 555.0);
    assert_eq!(design.working.reach_mm, 388.0);
}

#[test]
fn geometry_command_reads_active_ek75_size_without_active_frame() {
    let mut session = FrameSession::default();

    let reply = execute_vyndi_command(&mut session, "VY_GEOMETRY XS").unwrap();

    assert_eq!(reply.level, CommandLevel::Output);
    assert!(reply.message.contains("XS"));
    assert!(reply.message.contains("E-K75"));
    assert!(reply.message.contains("stack=520.0"));
    assert!(reply.message.contains("reach=365.0"));
    assert!(reply.message.contains("ST=450.0"));
    assert!(reply.message.contains("DSS_drop=55.0"));
    assert!(session.current().is_none());
}

#[test]
fn wheel_envelope_reports_candidate_cad_development_values() {
    let mut session = FrameSession::default();

    let reply = execute_vyndi_command(&mut session, "VY_WHEEL_ENVELOPE").unwrap();

    assert_eq!(reply.level, CommandLevel::Output);
    assert!(reply.message.contains("market_tyre_basis=35.0 mm"));
    assert!(reply.message.contains("CAD_width=39.0 mm"));
    assert!(reply.message.contains("radius=344.7 mm"));
    assert!(reply.message.contains("diameter=689.4 mm"));
    assert!(reply.message.contains("CANDIDATE"));
}

#[test]
fn clearance_check_does_not_claim_a_false_pass() {
    let mut session = FrameSession::default();
    execute_vyndi_command(&mut session, "VY_FRAME_NEW M").unwrap();

    let reply = execute_vyndi_command(&mut session, "VY_CLEARANCE_CHECK").unwrap();

    assert_eq!(reply.level, CommandLevel::Info);
    assert!(reply.message.contains("PENDING_BREP_AND_DEFORMED_CLEARANCE"));
}

#[test]
fn frame_validate_reports_not_release_ready_until_front_end_closes() {
    let mut session = FrameSession::default();
    execute_vyndi_command(&mut session, "VY_FRAME_NEW M").unwrap();

    let reply = execute_vyndi_command(&mut session, "VY_FRAME_VALIDATE").unwrap();

    assert_eq!(reply.level, CommandLevel::Info);
    assert!(reply.message.contains("MODEL_VALID"));
    assert!(reply.message.contains("NOT_RELEASE_READY"));
    assert!(reply.message.contains("wheelbase"));
    assert!(reply.message.contains("fork"));
    assert!(reply.message.contains("axle-to-crown"));
    assert!(reply.message.contains("8.0 mm"));
}

#[test]
fn unrelated_commands_are_not_claimed() {
    let mut session = FrameSession::default();
    assert!(execute_vyndi_command(&mut session, "LINE").is_none());
}

#[test]
fn no_space_size_aliases_work_from_the_normal_cad_command_line() {
    let mut session = FrameSession::default();

    let reply = execute_vyndi_command(&mut session, "VY_NEW_M").unwrap();

    assert_eq!(reply.level, CommandLevel::Output);
    assert_eq!(session.current().unwrap().size, FrameSize::M);
}


#[test]
fn brep_status_distinguishes_defined_section_math_from_open_monocoque_placement() {
    let mut session = FrameSession::default();
    let reply = execute_vyndi_command(&mut session, "VY_BREP_STATUS").unwrap();

    assert_eq!(reply.level, CommandLevel::Info);
    assert!(reply.message.contains("K75_PROFILE=DEFINED"));
    assert!(reply.message.contains("DT_AXIS=DEFINED"));
    assert!(reply.message.contains("SECTION_ORIGIN=OPEN"));
    assert!(reply.message.contains("G1_G2_NODE_LOFT=OPEN"));
    assert!(reply.message.contains("MONOCOQUE_3D=BLOCKED"));
}
