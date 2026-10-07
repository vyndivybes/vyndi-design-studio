# Toray Supplier-Reference Composite Cards

These values are imported from the official Toray technical data sheets previously supplied to the project.

**Governance classification: SUPPLIER_REFERENCE.**

Toray states these data are lot-average/reference values and are not intended for specification purposes. Therefore these cards may support preliminary studies and gap analysis, but they do **not** make a release-grade FEA model solver-ready.

## Imported composite properties

All values below are composite reference properties normalized to 60% fibre volume in the respective Toray sheet.

| Material | Source revision | E1 tensile modulus (MPa) | Xt (MPa) | Xc (MPa) | Yt 90° (MPa) | S12 in-plane shear (MPa) |
|---|---|---:|---:|---:|---:|---:|
| T700S | Rev. 11/24/2025 | 134000 | 2860 | 1450 | 81 | 136 |
| T800H | Rev. 1, 2018-04-13 | 168000 | 2920 | 1550 | 97 | 164 |
| T300 | Rev. 2025-04-22 | 140000 | 1820 | 1470 | 76 | 95 |
| M40J | Rev. 1, 2018-04-13 | 226000 | 2500 | 1270 | 63 | 123 |

## Source/cure context

- T700S: composite values normalized to 60% fibre volume; cured with epoxy at 130 °C in the current 2025 sheet.
- T800H: normalized to 60% fibre volume; cured with #2592 epoxy at 130 °C.
- T300: normalized to 60% fibre volume; cured with #2500 epoxy at 130 °C.
- M40J: normalized to 60% fibre volume; cured with #2592 epoxy at 130 °C.

## Still missing for the current orthotropic solver-readiness contract

The sheets do not close all required lamina inputs. Current blockers include:

```text
E2
G12
NU12
Yc
```

The project must obtain, derive under controlled assumptions, or validate those values for the actual selected fibre/resin/prepreg system before release-grade composite FEA.

## Important distinction

Raw-fibre properties in the Toray sheets are **not** automatically substituted into the lamina card. The imported E1/Xt/Xc/Yt/S12 values above come from the sheet's composite-properties table, not the fibre-properties table.

## Engine behavior

`toray_supplier_reference_cards()` imports these values with:

```text
PropertyAuthority::SupplierReference
```

and retains source document/revision/method metadata on every imported property.

`MaterialCard::solver_readiness()` remains BLOCKED whenever required properties are missing, assumed, or reference-only.
