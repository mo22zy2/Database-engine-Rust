use database_engine::storage::page::field::{Field, FieldError, FieldType};
use std::cmp::Ordering;

// ------------------------------------------------------------
// Construction / getters
// ------------------------------------------------------------

#[test]
fn field_typed_constructors_set_type_and_value() {
    let i = Field::new_int(42);
    assert_eq!(i.get_field_type(), FieldType::Int);
    assert!(!i.is_null());
    assert_eq!(i.get_value_int(), Ok(42));

    let d = Field::new_double(3.5);
    assert_eq!(d.get_field_type(), FieldType::Double);
    assert_eq!(d.get_value_double(), Ok(3.5));

    let b = Field::new_bool(true);
    assert_eq!(b.get_field_type(), FieldType::Bool);
    assert_eq!(b.get_value_bool(), Ok(true));

    let s = Field::new_string("hello");
    assert_eq!(s.get_field_type(), FieldType::String);
    assert_eq!(s.get_value_string(), Ok("hello"));
}

#[test]
fn null_field_reports_null_and_type() {
    let n = Field::null(FieldType::Int);
    assert_eq!(n.get_field_type(), FieldType::Int);
    assert!(n.is_null());
    assert_eq!(n.get_value_int(), Err(FieldError::NullValue));
    assert_eq!(n.get_field_size(), 0);
}

#[test]
fn wrong_type_getter_returns_type_mismatch() {
    let i = Field::new_int(1);
    assert_eq!(i.get_value_double(), Err(FieldError::TypeMismatch));
    assert_eq!(i.get_value_bool(), Err(FieldError::TypeMismatch));
    assert_eq!(i.get_value_string(), Err(FieldError::TypeMismatch));

    let s = Field::new_string("x");
    assert_eq!(s.get_value_int(), Err(FieldError::TypeMismatch));
}

// ------------------------------------------------------------
// Field sizes
// ------------------------------------------------------------

#[test]
fn field_size_matches_type() {
    assert_eq!(Field::new_int(0).get_field_size(), 4);
    assert_eq!(Field::new_double(0.0).get_field_size(), 8);
    assert_eq!(Field::new_bool(false).get_field_size(), 1);
    assert_eq!(Field::new_string("").get_field_size(), 0);
    assert_eq!(Field::new_string("abcd").get_field_size(), 4);
    assert_eq!(Field::null(FieldType::Int).get_field_size(), 0);
}

// ------------------------------------------------------------
// Serialization round-trips
// ------------------------------------------------------------

#[test]
fn serialize_deserialize_round_trip_all_types() {
    let cases: Vec<Field> = vec![
        Field::new_int(0),
        Field::new_int(-1),
        Field::new_int(i32::MAX),
        Field::new_int(i32::MIN),
        Field::new_double(0.0),
        Field::new_double(-1.25),
        Field::new_double(f64::MAX),
        Field::new_bool(false),
        Field::new_bool(true),
        Field::new_string(""),
        Field::new_string("ELFEEL"),
        Field::new_string("a very long string value"),
        Field::null(FieldType::Int),
        Field::null(FieldType::Double),
        Field::null(FieldType::Bool),
        Field::null(FieldType::String),
    ];

    for original in cases {
        let buffer = original.serialize_field();
        assert_eq!(buffer.len(), original.get_serialized_size());
        let restored = Field::deserialize_field(&buffer).unwrap();
        assert_eq!(restored, original);
        assert_eq!(restored.get_field_type(), original.get_field_type());
        assert_eq!(restored.is_null(), original.is_null());
    }
}

#[test]
fn deserialize_rejects_invalid_buffers() {
    // Too short.
    assert!(Field::deserialize_field(&[b'I']).is_err());
    assert!(Field::deserialize_field(&[b'I', 0]).is_err());
    assert!(Field::deserialize_field(&[b'I', 0, 0, 0, 0]).is_err());

    // Bad type byte.
    let mut buf = Field::new_int(1).serialize_field();
    buf[0] = b'X';
    assert_eq!(
        Field::deserialize_field(&buf),
        Err(FieldError::InvalidType)
    );

    // Negative size.
    let mut buf = Field::new_int(1).serialize_field();
    buf[2..6].copy_from_slice(&(-1i32).to_le_bytes());
    assert!(Field::deserialize_field(&buf).is_err());

    // Truncated int payload.
    let mut buf = Field::new_int(1).serialize_field();
    buf.truncate(6); // type + null + size, no payload
    assert!(Field::deserialize_field(&buf).is_err());

    // Bad UTF-8 for a string.
    let mut buf = Field::new_string("ok").serialize_field();
    buf[0] = b'S';
    buf[2..6].copy_from_slice(&(2i32).to_le_bytes());
    buf[6..8].copy_from_slice(b"\xff\xfe");
    assert!(Field::deserialize_field(&buf).is_err());

    // Null with non-zero size is invalid.
    let mut buf = Field::new_int(1).serialize_field();
    buf[1] = 1; // mark null
    buf[2..6].copy_from_slice(&(4i32).to_le_bytes());
    assert!(Field::deserialize_field(&buf).is_err());
}

#[test]
fn get_serialized_size_is_consistent() {
    let f = Field::new_string("hi");
    assert_eq!(f.get_serialized_size(), 1 + 1 + 4 + 2);
}

// ------------------------------------------------------------
// Comparison
// ------------------------------------------------------------

#[test]
fn compare_same_type_returns_ordering() {
    assert_eq!(
        Field::new_int(1).compare(&Field::new_int(2)),
        Some(Ordering::Less)
    );
    assert_eq!(
        Field::new_int(2).compare(&Field::new_int(1)),
        Some(Ordering::Greater)
    );
    assert_eq!(
        Field::new_int(1).compare(&Field::new_int(1)),
        Some(Ordering::Equal)
    );
    assert_eq!(
        Field::new_double(1.5).compare(&Field::new_double(1.5)),
        Some(Ordering::Equal)
    );
    assert_eq!(
        Field::new_bool(true).compare(&Field::new_bool(false)),
        Some(Ordering::Greater)
    );
    assert_eq!(
        Field::new_string("b").compare(&Field::new_string("a")),
        Some(Ordering::Greater)
    );
}

#[test]
fn compare_different_types_returns_none() {
    assert_eq!(
        Field::new_int(1).compare(&Field::new_string("1")),
        None
    );
    assert_eq!(
        Field::new_bool(true).compare(&Field::new_double(1.0)),
        None
    );
}

#[test]
fn compare_null_values_is_equal() {
    assert_eq!(
        Field::null(FieldType::Int).compare(&Field::null(FieldType::Int)),
        Some(Ordering::Equal)
    );
}

#[test]
fn partial_eq_and_partial_ord_match_compare() {
    let a = Field::new_int(5);
    let b = Field::new_int(5);
    let c = Field::new_int(9);
    assert!(a == b);
    assert!(a != c);
    assert!(a < c);
    assert!(c > a);
    assert!(a <= b);
    assert!(b >= a);
}

#[test]
fn display_renders_value_and_null() {
    assert_eq!(Field::new_int(7).to_string(), "7");
    assert_eq!(Field::new_string("x").to_string(), "x");
    assert_eq!(Field::null(FieldType::Bool).to_string(), "NULL");
}
