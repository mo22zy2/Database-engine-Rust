
use std::cmp::Ordering;
use std::fmt;

// ==========================================
// Field Type
// ==========================================

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FieldType {
    Int,
    Double,
    Bool,
    String,
}

// ==========================================
// Field Value
// ==========================================

#[derive(Debug, Clone, PartialEq)]
enum FieldValue {
    Int(i32),
    Double(f64),
    Bool(bool),
    String(String),
}

// ==========================================
// Field Struct
// ==========================================

#[derive(Debug, Clone)]
pub struct Field {
    field_type: FieldType,
    value: Option<FieldValue>,
}

// ==========================================
// Errors
// ==========================================

#[derive(Debug, PartialEq, Eq)]
pub enum FieldError {
    TypeMismatch,
    NullValue,
    InvalidBuffer,
    InvalidType,
}

impl fmt::Display for FieldError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            FieldError::TypeMismatch => write!(f, "Field type mismatch"),
            FieldError::NullValue => write!(f, "Field is null"),
            FieldError::InvalidBuffer => write!(f, "Invalid serialization buffer"),
            FieldError::InvalidType => write!(f, "Invalid field type"),
        }
    }
}

impl std::error::Error for FieldError {}

// ==========================================
// Constructors
// ==========================================

impl Field {

    pub fn new_int(value: i32) -> Self {
        Self {
            field_type: FieldType::Int,
            value: Some(FieldValue::Int(value)),
        }
    }

    pub fn new_double(value: f64) -> Self {
        Self {
            field_type: FieldType::Double,
            value: Some(FieldValue::Double(value)),
        }
    }

    pub fn new_bool(value: bool) -> Self {
        Self {
            field_type: FieldType::Bool,
            value: Some(FieldValue::Bool(value)),
        }
    }

    pub fn new_string(value: &str) -> Self {
        Self {
            field_type: FieldType::String,
            value: Some(FieldValue::String(value.to_string())),
        }
    }

    // Null constructor

    pub fn null(field_type: FieldType) -> Self {
        Self {
            field_type,
            value: None,
        }
    }

    // ======================================
    // Getters
    // ======================================

    pub fn get_field_type(&self) -> FieldType {
        self.field_type
    }

    pub fn is_null(&self) -> bool {
        self.value.is_none()
    }

    pub fn get_field_size(&self) -> usize {
        match &self.value {
            Some(FieldValue::Int(_)) => 4,
            Some(FieldValue::Double(_)) => 8,
            Some(FieldValue::Bool(_)) => 1,
            Some(FieldValue::String(s)) => s.len(),
            None => 0,
        }
    }

    pub fn get_value_int(&self) -> Result<i32, FieldError> {
        match &self.value {
            Some(FieldValue::Int(v)) => Ok(*v),
            None => Err(FieldError::NullValue),
            _ => Err(FieldError::TypeMismatch),
        }
    }

    pub fn get_value_double(&self) -> Result<f64, FieldError> {
        match &self.value {
            Some(FieldValue::Double(v)) => Ok(*v),
            None => Err(FieldError::NullValue),
            _ => Err(FieldError::TypeMismatch),
        }
    }

    pub fn get_value_bool(&self) -> Result<bool, FieldError> {
        match &self.value {
            Some(FieldValue::Bool(v)) => Ok(*v),
            None => Err(FieldError::NullValue),
            _ => Err(FieldError::TypeMismatch),
        }
    }

    pub fn get_value_string(&self) -> Result<&str, FieldError> {
        match &self.value {
            Some(FieldValue::String(v)) => Ok(v),
            None => Err(FieldError::NullValue),
            _ => Err(FieldError::TypeMismatch),
        }
    }

    // ======================================
    // Print
    // ======================================

    pub fn print_field(&self) {
        print!("{:<15}|", self);
    }

    // ======================================
    // Serialization
    // ======================================

    // Format:
    // [type: 1 byte]
    // [is_null: 1 byte]
    // [size: 4 bytes]
    // [value: variable size]

    pub fn serialize_field(&self) -> Vec<u8> {

        let mut buffer = Vec::new();

        // Save type
        let type_byte = match self.field_type {
            FieldType::Int => b'I',
            FieldType::Bool => b'B',
            FieldType::Double => b'D',
            FieldType::String => b'S',
        };

        buffer.push(type_byte);

        // Save is_null
        buffer.push(self.is_null() as u8);

        // Save size
        let size = self.get_field_size() as i32;
        buffer.extend_from_slice(&size.to_le_bytes());

        // Save value
        if let Some(value) = &self.value {
            match value {
                FieldValue::Int(v) => {
                    buffer.extend_from_slice(&v.to_le_bytes());
                }

                FieldValue::Double(v) => {
                    buffer.extend_from_slice(&v.to_le_bytes());
                }

                FieldValue::Bool(v) => {
                    buffer.push(*v as u8);
                }

                FieldValue::String(v) => {
                    buffer.extend_from_slice(v.as_bytes());
                }
            }
        }

        buffer
    }

    // ======================================
    // Deserialization
    // ======================================

    pub fn deserialize_field(buffer: &[u8]) -> Result<Self, FieldError> {

        if buffer.len() < 6 {
            return Err(FieldError::InvalidBuffer);
        }

        let field_type = match buffer[0] {
            b'I' => FieldType::Int,
            b'B' => FieldType::Bool,
            b'D' => FieldType::Double,
            b'S' => FieldType::String,
            _ => return Err(FieldError::InvalidType),
        };

        let is_null = buffer[1] != 0;

        let size = i32::from_le_bytes(
            buffer[2..6]
                .try_into()
                .map_err(|_| FieldError::InvalidBuffer)?
        );

        if size < 0 {
            return Err(FieldError::InvalidBuffer);
        }

        let size = size as usize;

        if is_null {
            if size != 0 {
                return Err(FieldError::InvalidBuffer);
            }

            return Ok(Self::null(field_type));
        }

        let data = buffer.get(6..)
            .ok_or(FieldError::InvalidBuffer)?;

        let value = match field_type {

            FieldType::Int => {
                if size != 4 || data.len() < 4 {
                    return Err(FieldError::InvalidBuffer);
                }

                FieldValue::Int(i32::from_le_bytes(
                    data[..4].try_into()
                        .map_err(|_| FieldError::InvalidBuffer)?
                ))
            }

            FieldType::Double => {
                if size != 8 || data.len() < 8 {
                    return Err(FieldError::InvalidBuffer);
                }

                FieldValue::Double(f64::from_le_bytes(
                    data[..8].try_into()
                        .map_err(|_| FieldError::InvalidBuffer)?
                ))
            }

            FieldType::Bool => {
                if size != 1 || data.len() < 1 {
                    return Err(FieldError::InvalidBuffer);
                }

                FieldValue::Bool(data[0] != 0)
            }

            FieldType::String => {
                if data.len() < size {
                    return Err(FieldError::InvalidBuffer);
                }

                let string = std::str::from_utf8(&data[..size])
                    .map_err(|_| FieldError::InvalidBuffer)?;

                FieldValue::String(string.to_string())
            }
        };

        Ok(Self {
            field_type,
            value: Some(value),
        })
    }

    // ======================================
    // Serialized Size
    // ======================================

    pub fn get_serialized_size(&self) -> usize {
        1 + 1 + 4 + self.get_field_size()
    }

    // ======================================
    // Comparison
    // ======================================

    pub fn compare(&self, other: &Self) -> Option<Ordering> {

        if self.field_type != other.field_type {
            return None;
        }

        // Two null fields of the same type compare as equal.
        if self.value.is_none() && other.value.is_none() {
            return Some(Ordering::Equal);
        }

        match (&self.value, &other.value) {

            (Some(FieldValue::Int(a)), Some(FieldValue::Int(b))) => {
                Some(a.cmp(b))
            }

            (Some(FieldValue::Double(a)), Some(FieldValue::Double(b))) => {
                a.partial_cmp(b)
            }

            (Some(FieldValue::Bool(a)), Some(FieldValue::Bool(b))) => {
                Some(a.cmp(b))
            }

            (Some(FieldValue::String(a)), Some(FieldValue::String(b))) => {
                Some(a.cmp(b))
            }

            _ => None,
        }
    }
}

// ==========================================
// Display
// ==========================================

impl fmt::Display for Field {

    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {

        match &self.value {

            Some(FieldValue::Int(v)) => write!(f, "{}", v),

            Some(FieldValue::Double(v)) => write!(f, "{}", v),

            Some(FieldValue::Bool(v)) => write!(f, "{}", v),

            Some(FieldValue::String(v)) => write!(f, "{}", v),

            None => write!(f, "NULL"),
        }
    }
}

// ==========================================
// Comparison Operators
// ==========================================

impl PartialEq for Field {

    fn eq(&self, other: &Self) -> bool {
        self.compare(other) == Some(Ordering::Equal)
    }
}

impl PartialOrd for Field {

    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        self.compare(other)
    }
}
