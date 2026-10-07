# VYNDI CAE / FEA Architecture

## Purpose

VYNDI CAE is a governed engineering layer above OpenCADStudio. OpenCADStudio remains the CAD host; solver execution remains external and replaceable.

The system must never turn incomplete, assumed, or untraceable engineering data into a release-grade FEA result.

## Pipeline

```text
VYNDI geometry authority
        ↓
material card / allowables
        ↓
laminate / ply book
        ↓
mesh definition + convergence evidence
        ↓
governed load case + boundary conditions
        ↓
solver-neutral analysis request
        ↓
external solver adapter
        ↓
stress / strain / displacement / reactions
        ↓
Tsai-Wu / Hashin / Max Stress
        ↓
evidence + hashes + solver provenance
        ↓
VIBPE review / VEDM release gate
```

## Authority states

Material properties carry one of:

- SUPPLIER — directly traceable to supplier documentation.
- DERIVED — calculated from controlled source data with derivation evidence.
- ASSUMED — provisional only; blocks release-grade solver readiness.
- VALIDATED — qualified by approved verification/validation evidence.

A material identity or product name by itself is never solver-ready.

## Required orthotropic material fields

Current solver-readiness contract requires:

```text
E1
E2
G12
NU12
XT
XC
YT
YC
S12
```

Density is supported but not yet a mandatory structural-solver readiness field.

No numeric value is embedded in the engine merely because a material designation is known.

## Laminate

Each ply records:

- material id
- cured thickness
- fibre angle

Empty laminates, non-positive thickness and non-finite angles are refused.

Future extensions will add zone ids, ply drops, drape/orientation mapping, symmetry/balance checks and manufacturing constraints without breaking the existing ply contract.

## Mesh

The current mesh contract supports:

- shell
- solid
- mixed

A positive target size is required. Mesh hash and convergence qualification are separate evidence fields so changing a mesh cannot silently reuse an old result.

## Standard FEA case registry

Case names are registered, but numeric loads and boundary conditions remain PENDING_AUTHORITY until separately governed:

```text
FEA-BB-TORSION
FEA-HT-BRAKE
FEA-SEAT-VERT
FEA-DROPOUT-LAT
FEA-LAT-STIFF
FEA-VERT-COMP
```

The registry intentionally does not invent load magnitudes.

## Solver architecture

`SolverAdapter` is the stable boundary.

Supported backend identities are reserved for:

- CalculiX
- Nastran
- Abaqus
- ANSYS
- Custom

The VYNDI CAD plugin does not embed a solver. An adapter prepares a solver deck, records the exact input hash, invokes the external solver and returns a governed run status.

A future local/open-source adapter can be added without changing the geometry, laminate, evidence or result contracts.

## Failure criteria

The governed result model reserves:

- Tsai-Wu
- Hashin
- Max Stress

Actual failure-index evaluation is blocked until the required material allowables and solver output are qualified.

## Evidence contract

A release-usable result requires provenance for:

- geometry revision
- material revision
- laminate revision
- mesh hash
- analysis case id
- solver name
- solver version
- solver input hash
- result hash

A raw stress plot without this provenance is UNQUALIFIED.

## OpenCADStudio commands

```text
VY_CAE_STATUS
VY_FEA_CASES
VY_CAE_VALIDATE
VY_FAILURE_CRITERIA
VY_CAE_PIPELINE
```

These are inspection/governance commands in v0.5. They do not execute an FEA solver.

## Release principle

```text
CAD-valid ≠ solver-ready
solver-complete ≠ validated
validated ≠ released
```

Each transition requires its own evidence and authority.
