# VYNDI Bicycle Design plugin

VYNDI Bicycle Design is the bicycle-specific engineering layer for OpenCADStudio.

## Architecture boundary

- OpenCADStudio remains the CAD host, renderer, document model and geometry-kernel surface.
- VYNDI engineering code remains under `plugins/vyndi_bicycle`.
- VYNDI commands use the `VY_` namespace.
- Persisted frame records use the `VYNDI_FRAME` XDATA application id.
- Solver execution remains external and replaceable.
- No OpenCADStudio core files are modified by the VYNDI integration milestone.

## v0.6 configuration control

Two authority levels are deliberately kept distinct:

```text
Frozen fit / handling baseline:
VEDM-301 Rev 5.3.8

Active CAD / FEA development branch:
VEDM-301 Rev 5.3.9 Candidate E-K75
```

E-K75 is **ACTIVE DEVELOPMENT / NOT RELEASED**.

The E-K75 branch inherits the frozen rider-fit and steering datums and introduces controlled development inputs for the DT/HT junction, K75 down tube, wheel envelope, DSS+ drop and fork A-C study.

## Geometry

Implemented:

- XS / S / M / L / XL geometry authority
- seat-tube length and DSS+ drop per size
- candidate fork offset and A-C studies
- candidate 35 mm tyre / 39 mm CAD envelope
- wheel radius 344.7 mm development envelope
- E-K75 DT/HT junction raised +8.0 mm along the existing steering axis
- controlled +6 to +10 mm junction sensitivity
- true K75 section math:
  - chord 62.0 mm
  - lateral thickness 17.7 mm
  - Kamm truncation 0.75
  - parent chord 82.667 mm
  - trailing face about 9.21 mm
- controlled wheel-relief morph stations
- ETT/STA closure residual reporting instead of forced datum closure

Still blocked:

- final K75 section-origin placement on the DT structural centreline
- G1/G2 HT/DT and BB node lofts
- exact all-size monocoque BRep
- final fork crown/blade surfaces and steering sweep
- exact static BRep and FEA-deformed clearance
- final all-size front-centre / wheelbase / trail / toe closure
- exact 3D DSS+ seatstay-junction construction

Use `VY_BREP_STATUS` to inspect this gate. The plugin will not fabricate those open definitions.

## Frame commands

```text
VY_STATUS
VY_NEW_XS
VY_NEW_S
VY_NEW_M
VY_NEW_L
VY_NEW_XL
VY_FRAME_NEW <XS|S|M|L|XL>
VY_FRAME_EDIT FIELD=VALUE [FIELD=VALUE ...]
VY_GEOMETRY [XS|S|M|L|XL]
VY_DRAW_REF
VY_DRAW_K75
VY_DRAW_FRAME
VY_LOAD_STATE
VY_REGEN
VY_BREP_STATUS
VY_WHEEL_ENVELOPE
VY_CLEARANCE_CHECK
VY_FRAME_VALIDATE
```

Edit aliases:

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

### Command-line note

OpenCADStudio normal command mode treats **Space as command submission**. Single-token commands are preferred. Commands with arguments can be entered in literal-input mode:

```text
>VY_FRAME_NEW M
>VY_FRAME_EDIT STACK=560 REACH=390
>VY_GEOMETRY XS
```

## CAD layers

Generated engineering geometry is separated by purpose:

```text
VYNDI_REFERENCE
VYNDI_K75_SECTION
VYNDI_FRAME_CENTERLINE
```

`VY_DRAW_K75` displays the true K75 section but does not claim that its placement on the 3D DT centreline is frozen.

## Persistence and regeneration

Generated frame entities carry versioned `VYNDI_FRAME` XDATA with a deterministic state hash.

The state records:

- schema version
- active authority revision
- size
- working geometry
- stable FNV-1a hash

Tampered or stale-authority records are refused.

`VY_REGEN` uses the active edited frame when the plugin session exists. After reopening a drawing, `VY_LOAD_STATE` or `VY_REGEN` can restore from XDATA.

## CAE / FEA — v0.6

The solver-neutral CAE engine is in:

```text
crates/vyndi_cae_engine
```

Live CAE commands:

```text
VY_CAE_STATUS
VY_MATERIAL_STATUS
VY_LAMINATE_STATUS
VY_FEA_CASES
VY_MESH_STATUS
VY_CAE_VALIDATE
VY_FAILURE_CRITERIA
VY_SOLVER_STATUS
VY_CAE_PIPELINE
```

### Materials

Official Toray sheets are imported as traceable `SUPPLIER_REFERENCE` data for:

- T700S
- T800H
- T300
- M40J

Reference values do **not** become specification allowables automatically.

Controlled working E-K75 development cards also exist for `UD-T700S` and `UD-T800S`. These are classified as assumed/working engineering data and therefore remain release-blocking.

### M down-tube laminate seed

```text
+45  T700S
  0  T800S
 90  T700S
  0  T700S
-45  T700S
  0  T800S   partial-span
+45  T700S
```

- 7 plies
- 1.578 mm nominal total
- 1.349 mm full-wrap contribution
- K75-specific R5/R6 optional patches remain inactive until FEA evidence requires them

### Mesh

A three-level convergence-plan contract is available from a governed/user-supplied base size:

```text
1.00 x base
0.75 x base
0.50 x base
```

No absolute mesh size is invented.

E-K75 local-refinement regions include:

- lower HT / DT load path
- HT/DT saddle
- K75 forward wall
- K75 trailing corners
- wheel-relief region
- DT/BB transition
- bearing ovalisation region

### FEA case registry

```text
FEA-BB-TORSION
FEA-HT-BRAKE
FEA-SEAT-VERT
FEA-DROPOUT-LAT
FEA-LAT-STIFF
FEA-VERT-COMP
```

Numeric loads and boundary conditions remain `PENDING_AUTHORITY`.

### Composite failure screening

Implemented:

- signed Tsai-Wu FI
- positive Tsai-Wu strength-ratio root
- F12 sensitivity bounds
- plane-stress Hashin initiation modes
- Max Stress criterion identity

The Tsai-Wu strength ratio solves the quadratic load-scaling equation; it is not approximated by `1/FI`.

### CalculiX adapter

The first solver adapter targets local/open CalculiX and can prepare deterministic composite shell decks with:

- S8R elements
- engineering-constants orthotropy
- named ply orientations
- composite shell sections
- explicit node sets
- boundary constraints
- nodal loads
- deterministic solver-input hash

Actual E-K75 execution remains `RUN_BLOCKED` until governed mesh, curved-shell orientation mapping, numeric loads/BCs, and complete required orthotropic inputs are available.

The plugin does not auto-run the solver.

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

Solver completion alone is never a release gate.

Required analysis provenance includes geometry/material/laminate revisions, mesh hash, case id, solver identity/version/input hash and result hash.

## Qualification

From `plugins/vyndi_bicycle`:

```powershell
cargo test --workspace
cargo build --release
```

The detailed v0.6 qualification gate is in:

```text
docs/V06_ENGINEERING_STATUS.md
```

Supporting CAE references:

```text
docs/CAE_ARCHITECTURE.md
docs/TORAY_REFERENCE_CARDS.md
```
