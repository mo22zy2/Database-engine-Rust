
use super::tuple::Tuple;

// ==========================================
// Constants
// ==========================================

pub const PAGE_SIZE: usize = 4096;

const HEADER_SIZE: usize = 20;
const SLOT_SIZE: usize = 12;

// ==========================================
// Page Header
// ==========================================

#[derive(Debug, Clone, Copy)]
struct PageHeader {
    page_id: i32,
    next_page_id: i32,
    num_of_tuples: i32,
    num_of_deleted_tuples: i32,
    offset_pointer: i32,
}

// ==========================================
// Slot
// ==========================================

#[derive(Debug, Clone, Copy)]
struct Slot {
    offset: i32,
    size: i32,
    is_deleted: bool,
}

// ==========================================
// Page
// ==========================================

pub struct Page {
    data: [u8; PAGE_SIZE],
}

// ==========================================
// Implementation
// ==========================================

impl Page {

    // ======================================
    // Constructor
    // ======================================

    pub fn new(page_id: i32) -> Self {

        let mut page = Self {
            data: [0; PAGE_SIZE],
        };

        let header = PageHeader {
            page_id,
            next_page_id: -1,
            num_of_tuples: 0,
            num_of_deleted_tuples: 0,
            offset_pointer: PAGE_SIZE as i32,
        };

        page.write_header(header);

        page
    }

    // ======================================
    // Read / Write Helpers
    // ======================================

    fn read_i32(&self, offset: usize) -> i32 {
        i32::from_le_bytes(
            self.data[offset..offset + 4]
                .try_into()
                .unwrap()
        )
    }

    fn write_i32(&mut self, offset: usize, value: i32) {
        self.data[offset..offset + 4]
            .copy_from_slice(&value.to_le_bytes());
    }

    // ======================================
    // Header Helpers
    // ======================================

    fn read_header(&self) -> PageHeader {

        PageHeader {
            page_id: self.read_i32(0),
            next_page_id: self.read_i32(4),
            num_of_tuples: self.read_i32(8),
            num_of_deleted_tuples: self.read_i32(12),
            offset_pointer: self.read_i32(16),
        }
    }

    fn write_header(&mut self, header: PageHeader) {

        self.write_i32(0, header.page_id);
        self.write_i32(4, header.next_page_id);
        self.write_i32(8, header.num_of_tuples);
        self.write_i32(12, header.num_of_deleted_tuples);
        self.write_i32(16, header.offset_pointer);
    }

    // ======================================
    // Slot Helpers
    // ======================================

    fn read_slot(&self, slot_num: usize) -> Slot {

        let offset = HEADER_SIZE + slot_num * SLOT_SIZE;

        Slot {
            offset: self.read_i32(offset),
            size: self.read_i32(offset + 4),
            is_deleted: self.data[offset + 8] != 0,
        }
    }

    fn write_slot(&mut self, slot_num: usize, slot: Slot) {

        let offset = HEADER_SIZE + slot_num * SLOT_SIZE;

        self.write_i32(offset, slot.offset);
        self.write_i32(offset + 4, slot.size);

        self.data[offset + 8] = slot.is_deleted as u8;

        // Padding
        self.data[offset + 9..offset + 12].fill(0);
    }

    // ======================================
    // Getter
    // ======================================

    pub fn get_page_id(&self) -> i32 {
        self.read_header().page_id
    }

    pub fn get_data(&self) -> &[u8; PAGE_SIZE] {
        &self.data
    }

    // ======================================
    // Insert Tuple
    // ======================================

    pub fn insert_tuple(&mut self, tuple: &Tuple) -> Option<usize> {

        let mut header = self.read_header();

        // Calculate tuple size with padding
        let tuple_size = tuple.get_tuple_size();

        let allocated_size = (tuple_size + 7) & !7;

        // Number of existing slots
        let num_of_slots = (
            header.num_of_tuples +
            header.num_of_deleted_tuples
        ) as usize;

        // Calculate free space
        let slot_directory_size = num_of_slots * SLOT_SIZE;

        let free_space = header.offset_pointer as usize
            - (HEADER_SIZE + slot_directory_size);

        // Check available space
        if free_space < allocated_size + SLOT_SIZE {
            return None;
        }

        // Serialize tuple
        let serialized = tuple.serialize_tuple();

        // Allocate space from the end of page
        header.offset_pointer -= allocated_size as i32;

        let tuple_offset = header.offset_pointer as usize;

        self.data[tuple_offset..tuple_offset + serialized.len()]
            .copy_from_slice(&serialized);

        // Clear padding
        self.data[tuple_offset + serialized.len()
            ..tuple_offset + allocated_size].fill(0);

        // Create slot
        let slot = Slot {
            offset: header.offset_pointer,
            size: allocated_size as i32,
            is_deleted: false,
        };

        self.write_slot(num_of_slots, slot);

        // Update header
        header.num_of_tuples += 1;

        self.write_header(header);

        Some(num_of_slots)
    }

    // ======================================
    // Get Tuple
    // ======================================

    pub fn get_tuple(&self, slot_num: usize) -> Option<Tuple> {

        let header = self.read_header();

        let total_slots = (
            header.num_of_tuples +
            header.num_of_deleted_tuples
        ) as usize;

        // Check slot bounds
        if slot_num >= total_slots {
            return None;
        }

        let slot = self.read_slot(slot_num);

        if slot.is_deleted {
            return None;
        }

        if slot.offset < 0 || slot.size <= 0 {
            return None;
        }

        let start = slot.offset as usize;
        let end = start.checked_add(slot.size as usize)?;

        if start < HEADER_SIZE + total_slots * SLOT_SIZE
            || end > PAGE_SIZE
        {
            return None;
        }

        // Deserialize tuple
        let tuple = Tuple::deserialize_tuple(
            &self.data[start..end]
        ).ok()?;

        if tuple.get_is_deleted() {
            return None;
        }

        Some(tuple)
    }

    // ======================================
    // Delete Tuple
    // ======================================

    pub fn delete_tuple(&mut self, slot_num: usize) -> bool {

        let mut header = self.read_header();

        let total_slots = (
            header.num_of_tuples +
            header.num_of_deleted_tuples
        ) as usize;

        if slot_num >= total_slots {
            return false;
        }

        let mut slot = self.read_slot(slot_num);

        if slot.is_deleted {
            return false;
        }

        if slot.offset < 0 || slot.size <= 0 {
            return false;
        }

        let start = slot.offset as usize;
        let end = match start.checked_add(slot.size as usize) {
            Some(end) => end,
            None => return false,
        };

        if start < HEADER_SIZE + total_slots * SLOT_SIZE
            || end > PAGE_SIZE
        {
            return false;
        }

        // Deserialize existing tuple
        let mut tuple = match Tuple::deserialize_tuple(
            &self.data[start..end]
        ) {
            Ok(tuple) => tuple,
            Err(_) => return false,
        };

        if tuple.get_is_deleted() {
            return false;
        }

        // Mark tuple as deleted
        tuple.mark_as_deleted();

        // Serialize it back
        let serialized = tuple.serialize_tuple();

        if serialized.len() > slot.size as usize {
            return false;
        }

        self.data[start..end].fill(0);

        self.data[start..start + serialized.len()]
            .copy_from_slice(&serialized);

        // Mark slot as deleted
        slot.is_deleted = true;

        self.write_slot(slot_num, slot);

        // Update header
        header.num_of_tuples -= 1;
        header.num_of_deleted_tuples += 1;

        self.write_header(header);

        true
    }

    // ======================================
    // Update Tuple
    // ======================================

    pub fn update_tuple(
        &mut self,
        slot_num: usize,
        new_tuple: &Tuple,
    ) -> Option<usize> {

        let header = self.read_header();

        let total_slots = (
            header.num_of_tuples +
            header.num_of_deleted_tuples
        ) as usize;

        if slot_num >= total_slots {
            return None;
        }

        let slot = self.read_slot(slot_num);

        if slot.is_deleted || slot.offset < 0 || slot.size <= 0 {
            return None;
        }

        let start = slot.offset as usize;
        let end = start.checked_add(slot.size as usize)?;

        if start < HEADER_SIZE + total_slots * SLOT_SIZE
            || end > PAGE_SIZE
        {
            return None;
        }

        let serialized = new_tuple.serialize_tuple();

        let old_size = slot.size as usize;
        let new_size = serialized.len();

        // New tuple fits in old space
        if new_size <= old_size {

            self.data[start..end].fill(0);

            self.data[start..start + new_size]
                .copy_from_slice(&serialized);

            return Some(slot_num);
        }

        // New tuple needs more space.
        // Insert first to avoid losing the old tuple
        // if the page has no available space.

        let new_slot = self.insert_tuple(new_tuple)?;

        self.delete_tuple(slot_num);

        Some(new_slot)
    }
}
