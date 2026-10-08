use ocs_plugin_api::host::EntityType;
use vyndi_bicycle::native_line_entities_from_commands;

#[test]
fn generated_line_commands_become_native_entities_on_the_requested_layer() {
    let commands = vec![
        "LINE 0.000000,0.000000 10.000000,20.000000".to_string(),
        "LINE 10.000000,20.000000 -5.000000,2.500000".to_string(),
    ];

    let entities =
        native_line_entities_from_commands(&commands, "VYNDI_FRAME_CENTERLINE").unwrap();

    assert_eq!(entities.len(), 2);
    for entity in &entities {
        let EntityType::Line(line) = entity else {
            panic!("expected Line entity");
        };
        assert_eq!(line.common.layer, "VYNDI_FRAME_CENTERLINE");
    }

    let EntityType::Line(first) = &entities[0] else { unreachable!() };
    assert_eq!(first.start.x, 0.0);
    assert_eq!(first.start.y, 0.0);
    assert_eq!(first.end.x, 10.0);
    assert_eq!(first.end.y, 20.0);
}

#[test]
fn malformed_line_command_is_refused_before_touching_the_host() {
    let commands = vec!["LINE 0,0".to_string()];
    assert!(native_line_entities_from_commands(&commands, "VYNDI_TEST").is_err());
}
