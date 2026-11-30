# Upgrades

## 0.2.0 — Renamed from signal-sema to signal-matrix

The crate, repository and public names were renamed: crate `signal-sema`
is `signal-matrix` (library `signal_sema` is `signal_matrix`), and the
vocabulary names that said Sema now say Matrix:

| Before | After |
| --- | --- |
| `SemaOperation`, `ArchivedSemaOperation`, `ToSemaOperation` | `MatrixOperation`, `ArchivedMatrixOperation`, `ToMatrixOperation` |
| `SemaOutcome`, `ArchivedSemaOutcome`, `ToSemaOutcome` | `MatrixOutcome`, `ArchivedMatrixOutcome`, `ToMatrixOutcome` |
| `SemaObservation`, `ArchivedSemaObservation` | `MatrixObservation`, `ArchivedMatrixObservation` |

The version is unchanged; this is a new repository, `signal-matrix`, and
the old `signal-sema` repository stays where it is. Nothing in this crate
stores a file: it holds no table name, so no stored name is kept from the
old crate. The wire shapes (variants, fields, their order) are unchanged.
The schema file `schema/signal-sema.concept.schema` is now
`schema/signal-matrix.concept.schema`.
