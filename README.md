# signal-matrix

Matrix observation vocabulary: payloadless operation classes
`Assert / Mutate / Retract / Match / Subscribe / Validate`, outcome
classes such as `Asserted / Matched / Subscribed`, and the
`MatrixObservation` record that composes both halves. Component daemons
consume this crate when they project their local executable Commands
and Effects into cross-component observer labels.

This crate is part of the signal-architecture migration that splits
the former `signal-core` into `signal-frame` (frame mechanics) and
`signal-matrix` (Matrix classification vocabulary). The migration plan lives
in the primary workspace at
`reports/designer/238-signal-architecture-redirection-contract-local-verbs.md`
and `reports/designer/239-signal-architecture-migration-plan.md`.

## What this crate owns

- `MatrixOperation` — the closed six-operation classification set.
- `OperationClass` — broad classification of operation effect.
- `MatrixOutcome` — the closed effect classification set.
- `MatrixObservation` — one operation class plus one outcome class.
- `Magnitude` — the ordered eight-level qualitative magnitude set.
- `ToMatrixOperation` / `ToMatrixOutcome` — projection traits implemented
  by component-local Command and Effect enums.
- `Bind`, `Wildcard`, `PatternField<T>` — the read-algebra pattern
  primitives that pair with `Match` and `Subscribe` payloads.
- `Slot<Payload>`, `Revision` — the typed-record identity values
  that `Mutate` and `Retract` address state with.

## What this crate does not own

- Frame envelope, handshake, exchange identifiers, async
  correlation, streams, reply plumbing — those live in
  `signal-frame`.
- Public component operation vocabulary — each `signal-<component>`
  defines its own domain verbs.
- `ReadPlan` operators (`Constrain` / `Project` / `Aggregate` /
  `Infer` / `Recurse`) — those belong in `matrix-engine` and in
  component contracts that publish their read plans.

See `ARCHITECTURE.md` for the layer diagram and the full constraint
set.
