use database_engine::storage::page::field::Field;
use database_engine::storage::page::page::Page;
use database_engine::storage::page::tuple::Tuple;

fn int_tuple(values: &[i32]) -> Tuple {
    let fields: Vec<Field> = values.iter().map(|v| Field::new_int(*v)).collect();
    Tuple::new(fields)
}

// ------------------------------------------------------------
// Construction
// ------------------------------------------------------------

#[test]
fn new_page_initializes_header() {
    let page = Page::new(42);
    assert_eq!(page.get_page_id(), 42);
}

// ------------------------------------------------------------
// Insert / Get
// ------------------------------------------------------------

#[test]
fn insert_then_get_returns_same_tuple() {
    let mut page = Page::new(1);
    let tuple = int_tuple(&[10, 20, 30]);
    let slot = page.insert_tuple(&tuple).expect("insert should succeed");
    assert_eq!(slot, 0);

    let got = page.get_tuple(slot).expect("get should succeed");
    assert_eq!(got.get_tuple_fields().len(), 3);
    assert_eq!(got.get_tuple_fields()[0], Field::new_int(10));
    assert_eq!(got.get_tuple_fields()[2], Field::new_int(30));
}

#[test]
fn multiple_inserts_are_retrievable_by_slot() {
    let mut page = Page::new(2);
    let t1 = int_tuple(&[1]);
    let t2 = int_tuple(&[2]);
    let t3 = int_tuple(&[3]);

    assert_eq!(page.insert_tuple(&t1), Some(0));
    assert_eq!(page.insert_tuple(&t2), Some(1));
    assert_eq!(page.insert_tuple(&t3), Some(2));

    assert_eq!(
        page.get_tuple(0).unwrap().get_tuple_fields()[0],
        Field::new_int(1)
    );
    assert_eq!(
        page.get_tuple(1).unwrap().get_tuple_fields()[0],
        Field::new_int(2)
    );
    assert_eq!(
        page.get_tuple(2).unwrap().get_tuple_fields()[0],
        Field::new_int(3)
    );
}

#[test]
fn insert_returns_none_when_page_is_full() {
    let mut page = Page::new(3);
    // Fill the page with small tuples until there is no room.
    loop {
        let tuple = int_tuple(&[1]);
        if page.insert_tuple(&tuple).is_none() {
            break;
        }
    }

    // One more insert must fail.
    assert!(page.insert_tuple(&int_tuple(&[99])).is_none());
}

#[test]
fn get_out_of_bounds_or_deleted_returns_none() {
    let mut page = Page::new(4);
    page.insert_tuple(&int_tuple(&[1]));

    assert!(page.get_tuple(1).is_none()); // no such slot
    assert!(page.get_tuple(100).is_none());

    page.delete_tuple(0);
    assert!(page.get_tuple(0).is_none()); // deleted
}

// ------------------------------------------------------------
// Delete
// ------------------------------------------------------------

#[test]
fn delete_tuple_marks_slot_deleted_and_get_returns_none() {
    let mut page = Page::new(5);
    assert_eq!(page.insert_tuple(&int_tuple(&[7])), Some(0));
    assert!(page.get_tuple(0).is_some());

    assert!(page.delete_tuple(0));
    assert!(page.get_tuple(0).is_none());

    // Deleting an already-deleted slot returns false.
    assert!(!page.delete_tuple(0));
}

#[test]
fn delete_nonexistent_slot_returns_false() {
    let mut page = Page::new(6);
    assert!(!page.delete_tuple(0));
    assert!(!page.delete_tuple(5));
}

// ------------------------------------------------------------
// Update
// ------------------------------------------------------------

#[test]
fn update_same_size_keeps_slot_and_changes_data() {
    let mut page = Page::new(7);
    assert_eq!(page.insert_tuple(&int_tuple(&[1, 2])), Some(0));

    let result = page.update_tuple(0, &int_tuple(&[9, 9]));
    assert_eq!(result, Some(0));

    let got = page.get_tuple(0).unwrap();
    assert_eq!(got.get_tuple_fields()[0], Field::new_int(9));
    assert_eq!(got.get_tuple_fields()[1], Field::new_int(9));
}

#[test]
fn update_larger_tuple_moves_to_new_slot() {
    let mut page = Page::new(8);
    // Small tuple first.
    assert_eq!(page.insert_tuple(&int_tuple(&[1])), Some(0));
    // Fill most of the page so a larger tuple likely needs a new slot.
    let _ = page.insert_tuple(&int_tuple(&[2]));

    // Replace slot 0 with a much larger tuple.
    let big: Vec<i32> = (0..50).collect();
    let result = page.update_tuple(0, &int_tuple(&big));
    assert!(result.is_some());
    let new_slot = result.unwrap();

    // The new tuple should be readable at its (possibly new) slot.
    let got = page.get_tuple(new_slot).unwrap();
    assert_eq!(got.get_tuple_fields().len(), 50);
    assert_eq!(got.get_tuple_fields()[0], Field::new_int(0));
    assert_eq!(got.get_tuple_fields()[49], Field::new_int(49));
}

#[test]
fn update_nonexistent_slot_returns_none() {
    let mut page = Page::new(9);
    assert!(page.update_tuple(0, &int_tuple(&[1])).is_none());
    page.insert_tuple(&int_tuple(&[1]));
    assert!(page.update_tuple(5, &int_tuple(&[2])).is_none());
}
