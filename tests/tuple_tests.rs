use database_engine::storage::page::field::{Field, FieldType};
use database_engine::storage::page::tuple::Tuple;

fn make_tuple(values: Vec<i32>) -> Tuple {
    let fields: Vec<Field> = values.into_iter().map(Field::new_int).collect();
    Tuple::new(fields)
}

// ------------------------------------------------------------
// Construction / getters
// ------------------------------------------------------------

#[test]
fn new_tuple_stores_fields_and_not_deleted() {
    let tuple = make_tuple(vec![1, 2, 3]);
    assert_eq!(tuple.get_tuple_fields().len(), 3);
    assert!(!tuple.get_is_deleted());
    assert!(!tuple.get_tuple_fields()[0].is_null());
}

#[test]
fn empty_tuple_is_allowed() {
    let tuple = Tuple::new(vec![]);
    assert_eq!(tuple.get_tuple_fields().len(), 0);
    assert_eq!(tuple.get_tuple_size(), 1 + 4);
}

#[test]
fn tuple_size_includes_header_and_all_fields() {
    let tuple = make_tuple(vec![10, 20]);
    let expected = 1 + 4 + 2 * (1 + 1 + 4 + 4); // type + null + size + int payload
    assert_eq!(tuple.get_tuple_size(), expected);
}

#[test]
fn mark_as_deleted_flips_flag() {
    let mut tuple = make_tuple(vec![1]);
    assert!(!tuple.get_is_deleted());
    tuple.mark_as_deleted();
    assert!(tuple.get_is_deleted());
}

// ------------------------------------------------------------
// Serialization round-trips
// ------------------------------------------------------------

#[test]
fn serialize_deserialize_round_trip() {
    let cases: Vec<Tuple> = vec![
        make_tuple(vec![]),
        make_tuple(vec![7]),
        make_tuple(vec![0, -1, i32::MAX, i32::MIN]),
        Tuple::new(vec![
            Field::new_int(1),
            Field::new_double(2.5),
            Field::new_bool(true),
            Field::new_string("abc"),
            Field::null(FieldType::Int),
        ]),
    ];

    for original in cases {
        let buffer = original.serialize_tuple();
        assert_eq!(buffer.len(), original.get_tuple_size());
        let restored = Tuple::deserialize_tuple(&buffer).unwrap();
        assert_eq!(restored.get_is_deleted(), original.get_is_deleted());
        assert_eq!(
            restored.get_tuple_fields().len(),
            original.get_tuple_fields().len()
        );
        for (a, b) in original
            .get_tuple_fields()
            .iter()
            .zip(restored.get_tuple_fields())
        {
            assert_eq!(a, b);
        }
    }
}

#[test]
fn serialized_size_matches_actual_buffer_length() {
    let tuple = make_tuple(vec![1, 2, 3]);
    let buffer = tuple.serialize_tuple();
    assert_eq!(buffer.len(), tuple.get_tuple_size());
}

#[test]
fn deserialize_rejects_invalid_buffers() {
    // Too short (needs is_deleted + size = 5 bytes).
    assert!(Tuple::deserialize_tuple(&[0]).is_err());
    assert!(Tuple::deserialize_tuple(&[0, 0, 0, 0]).is_err());

    // Size smaller than header.
    let mut buf = make_tuple(vec![1]).serialize_tuple();
    buf[1..5].copy_from_slice(&(3u32).to_le_bytes());
    assert!(Tuple::deserialize_tuple(&buf).is_err());

    // Size larger than buffer.
    let mut buf = make_tuple(vec![1]).serialize_tuple();
    buf[1..5].copy_from_slice(&(999u32).to_le_bytes());
    assert!(Tuple::deserialize_tuple(&buf).is_err());

    // Truncated field payload (size says more than present).
    let buf = Field::new_int(1).serialize_field();
    let mut tuple_buf = Vec::new();
    tuple_buf.push(0);
    tuple_buf.extend_from_slice(&(6 + buf.len() as u32).to_le_bytes());
    tuple_buf.extend_from_slice(&buf[..3]); // truncated field
    assert!(Tuple::deserialize_tuple(&tuple_buf).is_err());
}
