use vyndi_geometry_engine::{
    FrameSession, FrameSize, FrameStateRecord, GeometryField, ACTIVE_DEVELOPMENT_REV,
};

#[test]
fn working_frame_state_round_trips_with_stable_hash() {
    let mut session = FrameSession::default();
    session.new_frame(FrameSize::M);
    session.edit(GeometryField::Stack, 560.0).unwrap();
    session.edit(GeometryField::Reach, 390.0).unwrap();

    let state = FrameStateRecord::from_design(session.current().unwrap());
    let encoded = state.encode();
    let decoded = FrameStateRecord::decode(&encoded).unwrap();

    assert_eq!(decoded.size, FrameSize::M);
    assert_eq!(decoded.authority_revision, ACTIVE_DEVELOPMENT_REV);
    assert_eq!(decoded.stack_mm, 560.0);
    assert_eq!(decoded.reach_mm, 390.0);
    assert!(decoded.verify_hash());

    let mut restored = FrameSession::default();
    restored.restore_state(&decoded).unwrap();
    assert_eq!(restored.current().unwrap().working.stack_mm, 560.0);
    assert_eq!(restored.current().unwrap().working.reach_mm, 390.0);
    assert_eq!(restored.current().unwrap().authority.stack_mm, 555.0);
}

#[test]
fn tampered_state_is_refused() {
    let mut session = FrameSession::default();
    session.new_frame(FrameSize::M);
    let encoded = FrameStateRecord::from_design(session.current().unwrap()).encode();
    let tampered = encoded.replace("stack=555.000000", "stack=999.000000");

    assert!(FrameStateRecord::decode(&tampered).is_err());
}

#[test]
fn state_from_another_authority_is_refused() {
    let mut session = FrameSession::default();
    session.new_frame(FrameSize::M);
    let mut state = FrameStateRecord::from_design(session.current().unwrap());
    state.authority_revision = "OBSOLETE".to_string();
    state.rehash();

    let mut restored = FrameSession::default();
    assert!(restored.restore_state(&state).is_err());
}


#[test]
fn failed_restore_does_not_replace_the_existing_session() {
    let mut current = FrameSession::default();
    current.new_frame(FrameSize::S);
    current.edit(GeometryField::Reach, 377.0).unwrap();

    let mut source = FrameSession::default();
    source.new_frame(FrameSize::M);
    let mut invalid = FrameStateRecord::from_design(source.current().unwrap());
    invalid.stack_mm = -1.0;
    invalid.rehash();

    assert!(current.restore_state(&invalid).is_err());

    let design = current.current().expect("existing session must survive failed restore");
    assert_eq!(design.size, FrameSize::S);
    assert_eq!(design.working.reach_mm, 377.0);
    assert_eq!(design.working.stack_mm, 538.0);
}
