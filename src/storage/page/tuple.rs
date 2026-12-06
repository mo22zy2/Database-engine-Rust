
use super::field::{Field, FieldError};

// ==========================================
// Tuple Struct
// ==========================================

#[derive(Debug, Clone)]
pub struct Tuple {
    fields: Vec<Field>,
    is_deleted: bool,
    size: usize,
}

// ==========================================
// Tuple Implementation
// ==========================================

impl Tuple {

    // ======================================
    // Constructor
    // ======================================

    pub fn new(fields: Vec<Field>) -> Self {

        let mut size = 1 + 4; // is_deleted + size

        for field in &fields {
            size += field.get_serialized_size();
        }

        Self {
            fields,
            is_deleted: false,
            size,
        }
    }

    // ======================================
    // Getters
    // ======================================

    pub fn get_is_deleted(&self) -> bool {
        self.is_deleted
    }

    pub fn get_tuple_size(&self) -> usize {
        1 + 4 + self.fields
            .iter()
            .map(|field| field.get_serialized_size())
            .sum::<usize>()
    }

    pub fn get_tuple_fields(&self) -> &[Field] {
        &self.fields
    }

    // ======================================
    // Print Tuple
    // ======================================

    pub fn print_tuple(&self) {

        println!("--------------");

        if self.is_deleted {
            println!("DELETED");
        } else {
            println!("FOUND");
        }

        for field in &self.fields {
            field.print_field();
        }

        println!();
        println!("--------------");
    }

    // ======================================
    // Mark as Deleted
    // ======================================

    pub fn mark_as_deleted(&mut self) {
        self.is_deleted = true;
    }

    // ======================================
    // Serialization
    // ======================================

    pub fn serialize_tuple(&self) -> Vec<u8> {

        let mut buffer = Vec::with_capacity(self.size);

        // Serialize is_deleted
        buffer.push(self.is_deleted as u8);

        // Serialize size
        buffer.extend_from_slice(
            &(self.size as u32).to_le_bytes()
        );

        // Serialize fields
        for field in &self.fields {
            buffer.extend_from_slice(
                &field.serialize_field()
            );
        }

        buffer
    }

    // ======================================
    // Deserialization
    // ======================================

    pub fn deserialize_tuple(
        buffer: &[u8]
    ) -> Result<Self, FieldError> {

        if buffer.len() < 5 {
            return Err(FieldError::InvalidBuffer);
        }

        let is_deleted = buffer[0] != 0;

        let size = u32::from_le_bytes(
            buffer[1..5]
                .try_into()
                .map_err(|_| FieldError::InvalidBuffer)?
        ) as usize;

        if size < 5 || size > buffer.len() {
            return Err(FieldError::InvalidBuffer);
        }

        let mut fields = Vec::new();
        let mut offset = 5;

        // Deserialize each field
        while offset < size {

            if size - offset < 6 {
                return Err(FieldError::InvalidBuffer);
            }

            let field_size = i32::from_le_bytes(
                buffer[offset + 2..offset + 6]
                    .try_into()
                    .map_err(|_| FieldError::InvalidBuffer)?
            );

            if field_size < 0 {
                return Err(FieldError::InvalidBuffer);
            }

            let field_total_size = 6usize
                .checked_add(field_size as usize)
                .ok_or(FieldError::InvalidBuffer)?;

            let end = offset
                .checked_add(field_total_size)
                .ok_or(FieldError::InvalidBuffer)?;

            if end > size {
                return Err(FieldError::InvalidBuffer);
            }

            let field = Field::deserialize_field(
                &buffer[offset..end]
            )?;

            offset = end;

            fields.push(field);
        }

        Ok(Self {
            fields,
            is_deleted,
            size,
        })
    }
}
