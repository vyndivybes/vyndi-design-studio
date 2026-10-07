use vyndi_bicycle::reference_line_commands;
use vyndi_geometry_engine::{geometry_for, FrameSize};

#[test]
fn medium_reference_emits_seven_host_line_commands() {
    let commands = reference_line_commands(&geometry_for(FrameSize::M)).unwrap();

    assert_eq!(commands.len(), 7);
    assert!(commands.iter().all(|command| command.starts_with("LINE ")));
    assert_eq!(commands[0], "LINE 0.000000,0.000000 0.000000,555.000000");
    assert_eq!(commands[1], "LINE 0.000000,555.000000 388.000000,555.000000");
}

#[test]
fn cad_reference_commands_do_not_create_wheel_or_front_axle_geometry() {
    let commands = reference_line_commands(&geometry_for(FrameSize::M)).unwrap();

    assert!(!commands.iter().any(|command| command.contains("CIRCLE")));
    assert!(!commands.iter().any(|command| command.contains("WHEEL")));
}
