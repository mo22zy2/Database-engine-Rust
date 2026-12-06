# DB_Engine

A database storage engine built from scratch in Rust. This repository currently contains the page layer; buffer, disk, and higher-level components will be added in later stages.

## Build and test

```bash
cargo build
cargo test
```

## Components

### Field (`src/storage/page/field.rs`)

A typed value: `Int` (i32), `Double` (f64), `Bool`, or `String`. Fields can be null. Serialization uses a 1-byte type tag, a 1-byte null flag, a 4-byte size, and the value. Comparison is only defined between fields of the same type.

### Tuple (`src/storage/page/tuple.rs`)

A row of fields with a soft-delete flag. Serialization prepends the delete flag and total size to the serialized fields. Deleted tuples remain in storage but are skipped on read.

### Page (`src/storage/page/page.rs`)

A 4096-byte page containing a 20-byte header, a slot directory that grows from the front, and tuple data allocated from the end. Supported operations are insert, get, delete, and update. An update that does not fit reinserts the tuple into a new slot and deletes the old one.

## Tests

Tests are kept in `tests/`, one file per module:

- `tests/field_tests.rs`
- `tests/tuple_tests.rs`
- `tests/page_tests.rs`

Run all of them with `cargo test`.

## Roadmap

Planned for later stages:

- DiskManager
- BufferPoolManager and LRU replacement
- RID, Column, TableHeap, TableIterator
- BPlusTreeIndex and Catalog
