use vyndi_bicycle::k75_preview_line_commands;

#[test]
fn k75_preview_closes_true_kammtail_profile_with_line_segments() {
    let commands = k75_preview_line_commands(24).unwrap();

    assert!(commands.len() >= 48);
    assert!(commands.iter().all(|c| c.starts_with("LINE ")));
    let first = commands.first().unwrap();
    let last = commands.last().unwrap();
    assert!(first.contains("0.000000,0.000000"));
    assert!(last.ends_with("0.000000,0.000000"));
}

#[test]
fn k75_preview_rejects_insufficient_sampling() {
    assert!(k75_preview_line_commands(2).is_err());
}
