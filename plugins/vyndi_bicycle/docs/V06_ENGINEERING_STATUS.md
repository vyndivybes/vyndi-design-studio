# VYNDI Design Studio v0.6 Engineering Status

## Configuration control

- Frozen fit/handling baseline: `VEDM-301 Rev 5.3.8`.
- Active CAD/FEA development branch: `VEDM-301 Rev 5.3.9 Candidate E-K75`.
- E-K75 status: ACTIVE DEVELOPMENT / NOT RELEASED.
- The active branch inherits the frozen rider-fit and steering datums while changing controlled local DT/HT, K75, wheel-envelope and fork-development inputs.

## Geometry implemented

### Governed / controlled

- XS/S/M/L/XL fit matrix inherited from Rev 5.3.8.
- Size-specific seat-tube lengths and DSS+ drop values.
- Candidate E DT/HT junction: +8.0 mm along existing steering axis.
- Controlled sensitivity band: +6 to +10 mm.
- True K75 section:
  - retained chord 62.0 mm
  - maximum lateral thickness 17.7 mm
  - Kamm truncation ratio 0.75
  - theoretical parent chord 82.667 mm
  - nominal trailing face about 9.21 mm
- Wheel-relief morph station definitions.
- Candidate wheel envelope:
  - market tyre basis 35 mm
  - CAD width 39 mm
  - radius 344.7 mm
  - diameter 689.4 mm
- Candidate size-specific fork A-C and offsets.
- E-K75 down-tube structural axis regenerated to the raised junction.

### Still blocked / open

- Final section-origin placement relative to the DT structural centreline.
- G1/G2 HT/DT and BB node loft definitions.
- Exact all-size monocoque BRep.
- Final fork crown/blade surfaces and steering sweep.
- Final all-size wheelbase/front-centre/trail/toe closure.
- Exact static BRep clearance and FEA-deformed clearance.
- Exact DSS+ 3D seatstay-junction construction rule.

The software must not promote these open items to released geometry.

## CAD commands

```text
VY_NEW_XS
VY_NEW_S
VY_NEW_M
VY_NEW_L
VY_NEW_XL
VY_GEOMETRY
VY_DRAW_REF
VY_DRAW_K75
VY_DRAW_FRAME
VY_LOAD_STATE
VY_REGEN
VY_BREP_STATUS
VY_WHEEL_ENVELOPE
VY_CLEARANCE_CHECK
VY_FRAME_VALIDATE
VY_STATUS
```

### Persistence

Generated frame entities carry `VYNDI_FRAME` XDATA with:

- schema version
- active authority revision
- working geometry
- deterministic FNV-1a state hash

Tampered records and records from a different authority are refused.

`VY_REGEN` uses an active edited session when present. After a drawing is reopened and plugin state is empty, it falls back to the persisted XDATA state.

## Composite / laminate

### Supplier-reference material cards

Official Toray reference cards are available for T700S, T800H, T300 and M40J. These are classified as `SUPPLIER_REFERENCE`, not release allowables.

### E-K75 working material basis

Controlled development cards exist for:

- `UD-T700S`
- `UD-T800S`

These are intentionally `ASSUMED` working values. They may support development studies when complete, but they block release-grade readiness.

### M-size down-tube seed

Current first-pass sequence:

```text
+45 T700S
  0 T800S
 90 T700S
  0 T700S
-45 T700S
  0 T800S  [partial span]
+45 T700S
```

- total nominal ply thickness: 1.578 mm
- full-wrap contribution: 1.349 mm
- K75-specific optional R5/R6 patches: INACTIVE until FEA evidence requires them

## Mesh / FEA

### Case registry

```text
FEA-BB-TORSION
FEA-HT-BRAKE
FEA-SEAT-VERT
FEA-DROPOUT-LAT
FEA-LAT-STIFF
FEA-VERT-COMP
```

Numeric loads and boundary conditions remain `PENDING_AUTHORITY`.

### Mesh convergence

A solver-neutral three-level plan is implemented from a user/governed base size:

```text
1.00 x base
0.75 x base
0.50 x base
```

No absolute mesh size is invented.

### Local refinement registry

- HT lower bearing to DT
- HT/DT saddle
- K75 forward wall
- K75 trailing corners
- DT wheel-relief region
- DT/BB transition
- bearing ovalisation region

## Composite failure screening

Implemented:

- signed Tsai-Wu failure index
- positive Tsai-Wu strength-ratio root
- F12 sensitivity bounds
- plane-stress Hashin initiation modes
- Max Stress criterion identity

The Tsai-Wu strength ratio solves the quadratic scaling equation; it is not approximated by `1/FI`.

## CalculiX adapter

Implemented as an external, replaceable solver adapter.

Deck preparation supports:

- S8R shell elements
- orthotropic engineering constants
- named ply orientations
- composite shell sections
- explicit node sets
- governed boundary constraints
- governed nodal loads
- deterministic input hash
- explicit local execution function

### Actual E-K75 run gate

Current state: `RUN_BLOCKED`.

Reason:

- M shell mesh is not yet qualified.
- load magnitudes are not yet governed.
- boundary conditions are not yet governed.
- curved-shell/drape orientation mapping is not yet qualified.
- working UD-T700S does not yet have the complete governed 3D orthotropic constants required by a strict CalculiX engineering-constants card.
- no qualified mesh hash / solver input hash / result hash exists yet.

A synthetic complete material/case is used only to contract-test the deck generator.

## Evidence lifecycle

```text
DRAFT
  ↓
SOLVED_UNVALIDATED
  ↓
VALIDATED
  ↓
RELEASED
```

A solver-completed result cannot bypass validation.

Required result provenance includes:

- geometry revision
- material revision
- laminate revision
- mesh hash
- case id
- solver name/version
- solver-input hash
- result hash

## v0.6 qualification gate

Before v0.6 is considered workstation-qualified:

1. `cargo test --workspace` must pass with zero failures.
2. `cargo build --release` must pass.
3. OpenCADStudio must load plugin v0.6.0 / API v7.
4. `VY_NEW_M` and `VY_DRAW_FRAME` must create E-K75 governed centerlines.
5. `VY_DRAW_K75` must display the true 62 x 17.7 K75 section.
6. Save/reopen + `VY_LOAD_STATE` must recover persisted frame state.
7. Edit + `VY_REGEN` must replace old generated frame geometry without losing the edit.
8. `VY_BREP_STATUS` must remain BLOCKED for monocoque 3D.
9. CAE status commands must show development readiness without claiming release readiness.
10. CalculiX must remain RUN_BLOCKED until mesh/load/BC/material-orientation gates close.

No merge/release should occur if any of these gates fail.
