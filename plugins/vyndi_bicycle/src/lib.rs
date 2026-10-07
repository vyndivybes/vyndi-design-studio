//! VYNDI bicycle engineering add-on for OpenCADStudio.
//!
//! This crate is intentionally isolated from the OpenCADStudio host. Bicycle
//! domain behavior belongs here (or in domain-engine crates), while the CAD
//! host remains upstream-compatible.

use ocs_plugin_api::host::{BuiltinPlugin, HostApi};
use ocs_plugin_api::manifest::{ApiVersion, PluginManifest};
use ocs_plugin_api::ribbon::{
    CadModule, IconKind, ModuleEvent, RibbonGroup, RibbonItem, ToolDef,
};

static MANIFEST: PluginManifest = PluginManifest {
    id: "com.vayushastr.vyndi.bicycle",
    name: "VYNDI Bicycle Design",
    version: "0.1.0",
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
            vec![RibbonGroup {
                title: "Engineering",
                tools: vec![RibbonItem::LargeTool(ToolDef {
                    id: "VY_STATUS",
                    label: "Status",
                    icon: IconKind::Glyph("V"),
                    event: ModuleEvent::Command("VY_STATUS".to_string()),
                })],
            }]
        })
    }
}

struct VyndiPlugin;

impl BuiltinPlugin for VyndiPlugin {
    fn manifest(&self) -> &'static PluginManifest {
        plugin_manifest()
    }

    fn ribbon(&self) -> Box<dyn CadModule> {
        Box::new(VyndiModule)
    }

    fn dispatch(&self, host: &mut dyn HostApi, cmd: &str) -> bool {
        match cmd {
            "VY_STATUS" => {
                host.push_info("VYNDI Bicycle Design plugin ready");
                true
            }
            _ => false,
        }
    }
}

ocs_plugin_api::export_plugin!(VyndiPlugin);
