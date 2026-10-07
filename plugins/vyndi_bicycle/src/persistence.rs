use std::collections::BTreeSet;

use ocs_plugin_api::host::{ExtendedDataRecord, Handle, HostApi, XDataValue};
use vyndi_geometry_engine::FrameStateRecord;

pub const FRAME_XDATA_APP: &str = "VYNDI_FRAME";

pub fn write_frame_state(
    host: &mut dyn HostApi,
    handles: &[Handle],
    state: &FrameStateRecord,
) -> Result<(), String> {
    if handles.is_empty() {
        return Err("no generated entities available for VYNDI frame state".into());
    }
    let encoded = state.encode();

    for handle in handles {
        let mut record = ExtendedDataRecord::new(FRAME_XDATA_APP);
        record.add_value(XDataValue::String(
            "ROLE=VYNDI_FRAME_GENERATED".to_string(),
        ));
        record.add_value(XDataValue::String(encoded.clone()));
        if !host.write_record(*handle, record) {
            return Err(format!("failed to persist VYNDI frame state on handle {handle:?}"));
        }
    }
    Ok(())
}

pub fn read_frame_state(
    host: &dyn HostApi,
) -> Result<(FrameStateRecord, Vec<Handle>), String> {
    let mut handles = Vec::new();
    let mut states = BTreeSet::new();

    for entity in host.document().entities() {
        let handle = entity.common().handle;
        let Some(record) = host.read_record(handle, FRAME_XDATA_APP) else {
            continue;
        };
        let encoded = record.values.iter().find_map(|value| match value {
            XDataValue::String(text) if text.starts_with("VYNDI_FRAME_STATE_V") => {
                Some(text.clone())
            }
            _ => None,
        });
        if let Some(encoded) = encoded {
            handles.push(handle);
            states.insert(encoded);
        }
    }

    if handles.is_empty() {
        return Err("no persisted VYNDI frame state found in the active drawing".into());
    }
    if states.len() != 1 {
        return Err(format!(
            "drawing contains {} different VYNDI frame states; regeneration is ambiguous",
            states.len()
        ));
    }

    let encoded = states.into_iter().next().expect("one persisted state");
    let state = FrameStateRecord::decode(&encoded).map_err(|e| e.to_string())?;
    Ok((state, handles))
}

pub fn remove_frame_entities(
    host: &mut dyn HostApi,
    handles: &[Handle],
) -> Result<usize, String> {
    let mut removed = 0usize;
    for handle in handles {
        if host.remove_entity(*handle) {
            removed += 1;
        } else {
            return Err(format!("failed to remove VYNDI generated handle {handle:?}"));
        }
    }
    Ok(removed)
}
