//! Falsifiable witnesses for the [`MatrixOperation`] vocabulary and
//! the [`OperationClass`] classification.
//!
//! If a future change drifts the canonical NOTA text shape, the
//! rkyv archive layout, or the operation-class mapping, exactly one
//! of these tests breaks and names the variant that drifted.

#[cfg(feature = "nota-text")]
use nota::{NotaEncode, NotaSource};
use rkyv::rancor::Error as RkyvError;
use signal_matrix::{ArchivedMatrixOperation, MatrixOperation, OperationClass, ToMatrixOperation};

const CANONICAL: &str = include_str!("../examples/canonical.nota");

fn operations() -> [MatrixOperation; 6] {
    [
        MatrixOperation::Assert,
        MatrixOperation::Mutate,
        MatrixOperation::Retract,
        MatrixOperation::Match,
        MatrixOperation::Subscribe,
        MatrixOperation::Validate,
    ]
}

#[test]
fn matrix_operation_record_heads_are_stable() {
    let cases = [
        (MatrixOperation::Assert, "Assert"),
        (MatrixOperation::Mutate, "Mutate"),
        (MatrixOperation::Retract, "Retract"),
        (MatrixOperation::Match, "Match"),
        (MatrixOperation::Subscribe, "Subscribe"),
        (MatrixOperation::Validate, "Validate"),
    ];

    for (operation, head) in cases {
        assert_eq!(operation.as_record_head(), head);
        assert_eq!(MatrixOperation::from_record_head(head), Some(operation));
        assert!(
            CANONICAL.lines().any(|line| line == head),
            "examples/canonical.nota missing {head}"
        );
    }

    assert_eq!(MatrixOperation::from_record_head("Submit"), None);
}

#[test]
fn matrix_operation_classes_are_explicit() {
    assert_eq!(MatrixOperation::Assert.class(), OperationClass::Write);
    assert_eq!(MatrixOperation::Mutate.class(), OperationClass::Write);
    assert_eq!(MatrixOperation::Retract.class(), OperationClass::Write);
    assert_eq!(MatrixOperation::Match.class(), OperationClass::Read);
    assert_eq!(MatrixOperation::Subscribe.class(), OperationClass::Stream);
    assert_eq!(
        MatrixOperation::Validate.class(),
        OperationClass::Validation
    );
}

#[test]
fn matrix_operation_is_write_matches_class() {
    for operation in operations() {
        let class = operation.class();
        let expected = matches!(class, OperationClass::Write);
        assert_eq!(
            operation.is_write(),
            expected,
            "is_write disagreed with class for {operation:?} ({class:?})"
        );
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum ExampleCommand {
    Insert,
    Read,
    OpenStream,
}

impl ToMatrixOperation for ExampleCommand {
    fn to_matrix_operation(&self) -> MatrixOperation {
        match self {
            Self::Insert => MatrixOperation::Assert,
            Self::Read => MatrixOperation::Match,
            Self::OpenStream => MatrixOperation::Subscribe,
        }
    }
}

#[test]
fn component_commands_project_to_matrix_operation_classes() {
    let cases = [
        (ExampleCommand::Insert, MatrixOperation::Assert),
        (ExampleCommand::Read, MatrixOperation::Match),
        (ExampleCommand::OpenStream, MatrixOperation::Subscribe),
    ];

    for (command, operation) in cases {
        assert_eq!(command.to_matrix_operation(), operation);
    }
}

#[test]
fn matrix_operation_projects_to_itself() {
    for operation in operations() {
        assert_eq!(operation.to_matrix_operation(), operation);
    }
}

#[test]
#[cfg(feature = "nota-text")]
fn matrix_operations_round_trip_through_nota() {
    for operation in operations() {
        let encoded = operation.to_nota();
        assert_eq!(encoded, operation.as_record_head());

        let decoded = NotaSource::new(&encoded)
            .parse::<MatrixOperation>()
            .expect("decode");
        assert_eq!(decoded, operation);
    }
}

#[test]
fn matrix_operations_round_trip_through_rkyv() {
    for operation in operations() {
        let bytes = rkyv::to_bytes::<RkyvError>(&operation).expect("archive");
        let archived =
            rkyv::access::<ArchivedMatrixOperation, RkyvError>(&bytes).expect("access archive");
        let decoded: MatrixOperation =
            rkyv::deserialize::<MatrixOperation, RkyvError>(archived).expect("deserialize");
        assert_eq!(decoded, operation);
    }
}
