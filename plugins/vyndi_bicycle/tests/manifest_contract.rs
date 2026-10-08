use ocs_plugin_api::ribbon::CadModule;
use vyndi_bicycle::{plugin_manifest, VyndiModule};

#[test]
fn plugin_contract_is_vyndi_namespaced() {
    let manifest = plugin_manifest();

    assert_eq!(manifest.id, "com.vayushastr.vyndi.bicycle");
    assert_eq!(manifest.name, "VYNDI Bicycle Design");
    assert_eq!(manifest.version, "0.6.1");
    assert_eq!(manifest.api_version.major, 7);
    assert!(manifest.command_prefixes.contains(&"VY_"));
    assert!(manifest.xdata_apps.contains(&"VYNDI_FRAME"));
}

#[test]
fn ribbon_exposes_vyndi_bicycle_tab() {
    let module = VyndiModule;

    assert_eq!(module.id(), "vyndi_bicycle");
    assert_eq!(module.title(), "VYNDI Bicycle");
}
