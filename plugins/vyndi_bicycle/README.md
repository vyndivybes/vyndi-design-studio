# VYNDI Bicycle Design plugin

This directory is the VYNDI-specific bicycle engineering integration layer for OpenCADStudio.

## Boundary

- OpenCADStudio remains the CAD host.
- VYNDI bicycle commands use the `VY_` prefix.
- VYNDI frame records use the `VYNDI_FRAME` XDATA application id.
- Bicycle engineering logic lives in this plugin or independent domain-engine crates, not in OpenCADStudio core.
- Upstream CAD changes should be pulled from `HakanSeven12/OpenCADStudio` instead of duplicated into VYNDI code.

## Stage 2 geometry authority

The pure Rust crate at `crates/vyndi_geometry_engine` owns the current geometry-domain contract.

- Frozen authority: `VEDM-301 Rev 5.3.8`
- Sizes: XS / S / M / L / XL
- Frozen fields: stack, reach, head-tube length, seat-tube angle, head-tube angle, effective top tube, chainstay, BB drop
- Fork offsets remain candidate values and are never reported as frozen.
- Wheelbase and fork axle-to-crown remain unresolved in the current authority and are not invented.
- Tyre-width basis: 35 mm; wheel diameter/radius remain unresolved until authoritative data closes them.
- Working edits are isolated from the frozen authority and multi-field edits are transactional.

## Commands

```text
VY_STATUS
VY_NEW_XS
VY_NEW_S
VY_NEW_M
VY_NEW_L
VY_NEW_XL
VY_FRAME_NEW <XS|S|M|L|XL>   # use literal-input mode when typing this form
VY_FRAME_EDIT FIELD=VALUE [FIELD=VALUE ...]   # use literal-input mode
VY_GEOMETRY [XS|S|M|L|XL]
VY_WHEEL_ENVELOPE
VY_CLEARANCE_CHECK
VY_FRAME_VALIDATE
VY_DRAW_REF
```

Edit-field aliases:

```text
STACK
REACH
HT / HEAD_TUBE_LENGTH
STA / SEAT_TUBE_ANGLE
HTA / HEAD_TUBE_ANGLE
ETT / EFFECTIVE_TOP_TUBE
CS / CHAINSTAY
BB / BB_DROP
```

`VY_CLEARANCE_CHECK` intentionally returns `PENDING_CAD_GEOMETRY` until the CAD wheel envelope and interference measurements exist.

## Stage 3 CAD reference skeleton

After creating a working frame, run:

```text
VY_DRAW_REF
```

This generates seven ordinary OpenCADStudio LINE entities for the BB datum, stack, reach, head-tube segment, seat-tube axis, effective-top-tube datum, chainstay/rear-axle reference, and BB-drop datum. The rear axle is derived from chainstay length plus BB drop. Front axle and wheel radius remain unresolved and are not drawn.

If OpenCADStudio reports that scripted commands are disabled, enable them once with `SCRIPTCOMMANDS 1` and rerun `VY_DRAW_REF`.

## Qualification

From `plugins/vyndi_bicycle`:

```powershell
cargo test --workspace
cargo build --release
```


### OpenCADStudio command-line note

In normal CAD command mode, **Space submits the current command**. Therefore commands that contain arguments must either be launched from a ribbon tool/programmatic dispatch or entered in OpenCADStudio literal-input mode.

Examples:

```text
VY_NEW_M
VY_GEOMETRY
VY_FRAME_VALIDATE
>VY_FRAME_NEW M
>VY_FRAME_EDIT STACK=560 REACH=390
>VY_GEOMETRY XS
```

The leading `>` keeps spaces literal until Enter is pressed.


## Stage 4 governed frame-centerline study

After creating a working size, run:

```text
VY_DRAW_FRAME
```

This draws five governed centerlines on the dedicated `VYNDI_FRAME_CENTERLINE` layer:

- seat-tube axis
- top-tube ETT datum
- down tube
- head tube
- chainstay

The command also reports the signed ETT/STA closure residual at the stack plane. ETT and STA remain independent authority datums; neither is silently moved to force a cosmetic closure.

The DSS+ seatstay is not generated yet because its drop/junction location is still pending authority. Front axle and wheel geometry also remain unresolved. Stage-3 reference geometry is now generated on the separate `VYNDI_REFERENCE` layer.


## Integrated CAE / FEA foundation — v0.5

The consolidated integration branch now includes a solver-neutral CAE engine at `crates/vyndi_cae_engine`.

Current live commands:

```text
VY_CAE_STATUS
VY_MATERIAL_STATUS
VY_FEA_CASES
VY_CAE_VALIDATE
VY_FAILURE_CRITERIA
VY_CAE_PIPELINE
```

The CAE engine currently governs:

- orthotropic material-card authority states
- solver-readiness gates for required material properties
- laminate / ply validation and total thickness
- shell / solid / mixed mesh contracts
- mesh hash and convergence qualification fields
- standard bicycle FEA case registry
- independent load and boundary-condition authority
- Tsai-Wu, Hashin and Max Stress criterion identities
- replaceable external solver-adapter interface
- solver input hash / version provenance
- stress, strain, displacement and failure-index result envelope
- VEDM-style analysis evidence requirements

No numeric load magnitude, boundary condition, material allowable or solver result is invented merely to make the pipeline appear complete.

The full design is documented in `docs/CAE_ARCHITECTURE.md`. The official Toray supplier-reference cards and remaining lamina-data gaps are documented in `docs/TORAY_REFERENCE_CARDS.md`.
