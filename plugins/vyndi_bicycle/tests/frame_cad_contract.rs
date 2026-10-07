use vyndi_bicycle::frame_line_commands;
use vyndi_geometry_engine::{geometry_for, FrameSize};

#[test]
fn medium_frame_study_emits_five_centerline_commands() {
    let commands = frame_line_commands(&geometry_for(FrameSize::M)).unwrap();

    assert_eq!(commands.len(), 5);
    assert!(commands.iter().all(|command| command.starts_with("LINE ")));
}

#[test]
fn frame_study_does_not_fabricate_seatstay_or_front_wheel() {
    let commands = frame_line_commands(&geometry_for(FrameSize::M)).unwrap();

    assert_eq!(commands.len(), 5);
    assert!(!commands.iter().any(|command| command.contains("CIRCLE")));
    assert!(!commands.iter().any(|command| command.contains("WHEEL")));
}
