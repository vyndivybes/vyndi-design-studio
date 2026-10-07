# VYNDI Bicycle Design plugin

This directory is the VYNDI-specific bicycle engineering integration layer for
OpenCADStudio.

## Boundary

- OpenCADStudio remains the CAD host.
- VYNDI bicycle commands use the `VY_` prefix.
- VYNDI frame records use the `VYNDI_FRAME` XDATA application id.
- Bicycle engineering logic should live in this plugin or independent domain
  engine crates, not in OpenCADStudio core.
- Upstream CAD changes should be pulled from `HakanSeven12/OpenCADStudio`
  instead of duplicated into VYNDI code.

## Stage 1 qualification

From this directory:

```powershell
cargo test
cargo build --release
```

The initial qualification proves the plugin contract, namespace and ribbon
identity before frame-generation behavior is introduced.
