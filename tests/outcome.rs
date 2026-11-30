//! Falsifiable witnesses for outcome-side Matrix classification.

#[cfg(feature = "nota-text")]
use nota::{NotaEncode, NotaSource};
use rkyv::rancor::Error as RkyvError;
use signal_matrix::{
    ArchivedMatrixObservation, ArchivedMatrixOutcome, MatrixObservation, MatrixOperation,
    MatrixOutcome, ToMatrixOperation, ToMatrixOutcome,
};

const CANONICAL: &str = include_str!("../examples/canonical.nota");

fn outcomes() -> [MatrixOutcome; 7] {
    [
        MatrixOutcome::Asserted,
        MatrixOutcome::Mutated,
        MatrixOutcome::Retracted,
        MatrixOutcome::Matched,
        MatrixOutcome::Subscribed,
        MatrixOutcome::Validated,
        MatrixOutcome::NoChange,
    ]
}

#[test]
fn matrix_observation_projects_to_short_header() {
    let observation = MatrixObservation::new(MatrixOperation::Assert, MatrixOutcome::Asserted);

    assert_eq!(
        observation.log_variant().to_le_bytes(),
        [0, 0, 0, 0, 0, 0, 0, 0]
    );

    let observation = MatrixObservation::new(MatrixOperation::Match, MatrixOutcome::Matched);
    assert_eq!(
        observation.log_variant().to_le_bytes(),
        [3, 3, 1, 0, 0, 0, 0, 0]
    );
}

#[test]
fn matrix_outcome_record_heads_are_stable() {
    let cases = [
        (MatrixOutcome::Asserted, "Asserted"),
        (MatrixOutcome::Mutated, "Mutated"),
        (MatrixOutcome::Retracted, "Retracted"),
        (MatrixOutcome::Matched, "Matched"),
        (MatrixOutcome::Subscribed, "Subscribed"),
        (MatrixOutcome::Validated, "Validated"),
        (MatrixOutcome::NoChange, "NoChange"),
    ];

    for (outcome, head) in cases {
        assert_eq!(outcome.as_record_head(), head);
        assert_eq!(MatrixOutcome::from_record_head(head), Some(outcome));
        assert!(
            CANONICAL.lines().any(|line| line == head),
            "examples/canonical.nota missing {head}"
        );
    }

    assert_eq!(MatrixOutcome::from_record_head("Changed"), None);
}

#[test]
fn matrix_operation_projects_to_short_header_root_byte() {
    let cases = [
        (MatrixOperation::Assert, 0),
        (MatrixOperation::Mutate, 1),
        (MatrixOperation::Retract, 2),
        (MatrixOperation::Match, 3),
        (MatrixOperation::Subscribe, 4),
        (MatrixOperation::Validate, 5),
    ];

    for (operation, byte) in cases {
        assert_eq!(
            operation.log_variant().to_le_bytes(),
            [byte, 0, 0, 0, 0, 0, 0, 0]
        );
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum ExampleCommand {
    Insert,
    Read,
}

impl ToMatrixOperation for ExampleCommand {
    fn to_matrix_operation(&self) -> MatrixOperation {
        match self {
            Self::Insert => MatrixOperation::Assert,
            Self::Read => MatrixOperation::Match,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum ExampleEffect {
    Inserted,
    Read,
}

impl ToMatrixOutcome for ExampleEffect {
    fn to_matrix_outcome(&self) -> MatrixOutcome {
        match self {
            Self::Inserted => MatrixOutcome::Asserted,
            Self::Read => MatrixOutcome::Matched,
        }
    }
}

#[test]
fn component_effects_project_to_matrix_outcomes() {
    let cases = [
        (ExampleEffect::Inserted, MatrixOutcome::Asserted),
        (ExampleEffect::Read, MatrixOutcome::Matched),
    ];

    for (effect, outcome) in cases {
        assert_eq!(effect.to_matrix_outcome(), outcome);
    }
}

#[test]
fn matrix_outcome_projects_to_itself() {
    for outcome in outcomes() {
        assert_eq!(outcome.to_matrix_outcome(), outcome);
    }
}

#[test]
fn matrix_observation_composes_command_and_effect_projection() {
    let asserted =
        MatrixObservation::from_projection(&ExampleCommand::Insert, &ExampleEffect::Inserted);
    let matched = MatrixObservation::from_projection(&ExampleCommand::Read, &ExampleEffect::Read);

    assert_eq!(
        asserted,
        MatrixObservation::new(MatrixOperation::Assert, MatrixOutcome::Asserted)
    );
    assert_eq!(
        matched,
        MatrixObservation::new(MatrixOperation::Match, MatrixOutcome::Matched)
    );
}

#[test]
#[cfg(feature = "nota-text")]
fn matrix_outcomes_round_trip_through_nota() {
    for outcome in outcomes() {
        let encoded = outcome.to_nota();
        assert_eq!(encoded, outcome.as_record_head());

        let decoded = NotaSource::new(&encoded)
            .parse::<MatrixOutcome>()
            .expect("decode");
        assert_eq!(decoded, outcome);
    }
}

#[test]
#[cfg(feature = "nota-text")]
fn matrix_observation_round_trips_through_nota() {
    let observation = MatrixObservation::new(MatrixOperation::Subscribe, MatrixOutcome::Subscribed);
    let encoded = observation.to_nota();
    let decoded = NotaSource::new(&encoded)
        .parse::<MatrixObservation>()
        .expect("decode");
    assert_eq!(decoded, observation);
}

#[test]
fn matrix_outcomes_round_trip_through_rkyv() {
    for outcome in outcomes() {
        let bytes = rkyv::to_bytes::<RkyvError>(&outcome).expect("archive");
        let archived =
            rkyv::access::<ArchivedMatrixOutcome, RkyvError>(&bytes).expect("access archive");
        let decoded: MatrixOutcome =
            rkyv::deserialize::<MatrixOutcome, RkyvError>(archived).expect("deserialize");
        assert_eq!(decoded, outcome);
    }
}

#[test]
fn matrix_observation_round_trips_through_rkyv() {
    let observation = MatrixObservation::new(MatrixOperation::Retract, MatrixOutcome::Retracted);
    let bytes = rkyv::to_bytes::<RkyvError>(&observation).expect("archive");
    let archived =
        rkyv::access::<ArchivedMatrixObservation, RkyvError>(&bytes).expect("access archive");
    let decoded: MatrixObservation =
        rkyv::deserialize::<MatrixObservation, RkyvError>(archived).expect("deserialize");
    assert_eq!(decoded, observation);
}
