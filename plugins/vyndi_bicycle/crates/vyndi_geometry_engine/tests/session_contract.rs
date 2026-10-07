use vyndi_geometry_engine::{
    FrameSession, FrameSize, GeometryField, ValidationState,
};

#[test]
fn new_frame_starts_from_active_ek75_with_frozen_fit_datums() {
    let mut session = FrameSession::default();
    session.new_frame(FrameSize::M);

    let design = session.current().expect("current frame");
    assert_eq!(design.size, FrameSize::M);
    assert_eq!(design.authority.stack_mm, 555.0);
    assert_eq!(design.working.stack_mm, 555.0);
    assert_eq!(design.authority.status, vyndi_geometry_engine::AuthorityStatus::ActiveDevelopment);
    assert!(!design.is_modified());
}

#[test]
fn working_edit_never_mutates_authority() {
    let mut session = FrameSession::default();
    session.new_frame(FrameSize::M);
    session.edit(GeometryField::Stack, 560.0).unwrap();

    let design = session.current().unwrap();
    assert_eq!(design.authority.stack_mm, 555.0);
    assert_eq!(design.working.stack_mm, 560.0);
    assert!(design.is_modified());
}

#[test]
fn invalid_geometry_edit_is_rejected() {
    let mut session = FrameSession::default();
    session.new_frame(FrameSize::M);

    assert!(session.edit(GeometryField::Reach, -1.0).is_err());
    assert_eq!(session.current().unwrap().working.reach_mm, 388.0);
}

#[test]
fn validation_separates_model_integrity_from_release_readiness() {
    let mut session = FrameSession::default();
    session.new_frame(FrameSize::M);

    let report = session.validate().unwrap();

    assert_eq!(report.state, ValidationState::ModelValidNotReleaseReady);
    assert!(report.model_valid);
    assert!(!report.release_ready);
    assert!(report.unresolved.iter().any(|item| item.contains("wheelbase")));
    assert!(report.unresolved.iter().any(|item| item.contains("fork")));
    assert!(report.candidates.iter().any(|item| item.contains("axle-to-crown")));
}

#[test]
fn edited_frame_reports_authority_deviation() {
    let mut session = FrameSession::default();
    session.new_frame(FrameSize::M);
    session.edit(GeometryField::Reach, 390.0).unwrap();

    let report = session.validate().unwrap();

    assert!(report.deviations.iter().any(|item| item.contains("reach")));
}
