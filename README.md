#  DataBase Engine from Scratch using Rust

> A database engine built from the ground up in Rust — one layer at a time.

Most databases are magic boxes. This one isn't. It's a from-scratch storage engine where you can *see* every byte: fields, tuples, pages, a buffer pool, and an LRU evictor. No ORM, no magic — just the machinery that makes a database a database.

---

## What this is (and what it isn't)

| This part covers | Coming next |
|---|---|
| Typed fields & tuples | B+Tree indexes |
| 4 KB paged storage | Rows with RIDs |
| An on-disk page manager | Table heaps & iterators |
| A buffer pool with LRU eviction | A catalog / schema registry |
| Full test coverage | Query execution (maybe SQL) |

Think of it as **Part 1** of a story: the storage core. Part 2 will turn these raw pages into actual tables you can scan and index.

---

## ⚡ Quickstart

```bash
# Build
cargo build

# Run the demo (creates DB.bin, pins a page, prints success)
cargo run

# Run all 63 tests
cargo test
```

The demo in `main.rs` is deliberately tiny:

```rust
let mut dm = DiskManager::new("DB.bin")?;
let mut bpm = BufferPoolManager::new(&mut dm);
bpm.new_page(1)?;
println!("Page created successfully!");
```

That's the whole stack in four lines: a file on disk, a cache in memory, and a page in that cache.

---

## The big picture

```
┌──────────────────────────────────────────────────────────────┐
│  main.rs   ──  future: TableHeap, Catalog, Query Engine       │
├──────────────────────────────────────────────────────────────┤
│  BufferPoolManager  ◀──▶  LRUReplacement                     │  ← in-memory cache
│  100 frames · pinning · dirty tracking · eviction           │
├──────────────────────────────────────────────────────────────┤
│  DiskManager                                                  │  ← file I/O
│  page 0 = metadata · page directory · freed offsets         │
├──────────────────────────────────────────────────────────────┤
│  Page  ──▶  Tuple  ──▶  Field                                │  ← byte layouts
└──────────────────────────────────────────────────────────────┘
```

Each layer only talks to its neighbors. The buffer pool never knows about tuples. The disk manager never knows about buffer pools. Clean seams.

---

## Anatomy of a byte

This engine is defined by its binary formats. Here's what's actually in the bits.

### Field — one typed value

```
┌──────┬─────────┬──────────┬─────────────────┐
│ type │ is_null │ size(4B) │ value (variable) │
│ 1 B  │   1 B   │  LE i32  │  I / D / B / S   │
└──────┴─────────┴──────────┴─────────────────┘
```
`I`=Int · `D`=Double · `B`=Bool · `S`=String. Nulls carry size 0 and no payload.

### Tuple — one row

```
┌───────────┬──────────┬───────────────────────────┐
│ deleted   │ size(4B) │ field · field · field...  │
│   1 B     │  LE u32  │  (each serialized field)  │
└───────────┴──────────┴───────────────────────────┘
```
Deletion is a *soft* flag — the bytes stay put, but reads skip it.

### Page — 4096 bytes of organized chaos

```
offset 0    ┌───────────────────────────────┐
            │ HEADER (20 B)                 │
            │ id · next · counts · ptr      │
offset 20   ├───────────────────────────────┤
            │ SLOT DIRECTORY (12 B each)    │  ← grows downward
            │ [offset][size][deleted]       │
            ├───────────────────────────────┤
            │           FREE SPACE          │
            │     tuples grow up ↑          │
offset 4096 └───────────────────────────────┘
```

Insert carves space from the end and appends a slot. Same-size update rewrites in place. Larger update inserts a new tuple elsewhere and deletes the old one — so you never lose data if the page is full.

---

## Disk: where bytes live forever

`DiskManager` owns one file with a clever twist: **page 0 is metadata**, not data.

```
┌──────────────────────────────────────────────┐
│ PAGE 0  —  the "table of contents"           │
│ capacity · filename · page directory         │
│ [page_id → file offset] · freed offsets     │
├──────────────────────────────────────────────┤
│ PAGE 1, 2, 3... — your actual data           │
└──────────────────────────────────────────────┘
```

- **Page directory** maps `page_id → file offset`
- **Deleted pages** aren't erased — their offsets go on a free list and get recycled
- **Growth** doubles capacity when the directory fills; it never shrinks
- On `Drop`, metadata is written back automatically

---

## The buffer pool (and the one rule you must not break)

100 frames in memory sit between you and the disk. Fetch a page, scribble on it, unpin it. Eviction picks the least-recently-used *unpinned* page and flushes it if dirty.

> **The pin rule:** `fetch_page()` increments a pin counter. **Pinned pages cannot be evicted.** If you forget to `unpin_page()`, a busy system will eventually hit *"No available frame: all pages are pinned"* — this actually happened during testing with 150 pages in a 100-frame pool!

```rust
let frame = bpm.fetch_page(7)?;     // pin count = 1 (or more)
frame[0..4].copy_from_slice(&data); // scribble
bpm.mark_as_dirty(7);
bpm.unpin_page(7, true);            // release the pin — don't forget!
```

`LRUReplacement` does the heavy lifting: a sentinel doubly-linked list with O(1) lookups. Touch a page → it jumps to the front. Need a frame → the tail gets evicted.

---

## How a write actually flows

1. **`bpm.new_page(7)`** — a frame is initialized with a fresh `Page` and marked pinned + dirty
2. **`bpm.fetch_page(7)`** — you get `&mut [u8]` to that frame (pin count goes up again)
3. **Insert a tuple** — bytes are written directly into the frame via the `Page` layout
4. **`mark_as_dirty` + `unpin_page`** — release the pin so the frame can be evicted later
5. **Eviction or `flush_all()`** — `DiskManager.write_page()` seeks to the directory offset and writes 4096 bytes
6. **`Drop`** — `save_dm()` writes page 0, so the directory survives
7. **Reopen** — `DiskManager::new()` loads metadata; `fetch_page(7)` reads the bytes back

Round trip complete. That's a database.

---

## Tests

**63 tests. Zero warnings. Zero tolerance for regressions.**

All tests live in `tests/` — one file per module, plus full-stack integration tests. No `#[cfg(test)]` clutter in `src/`.

| File | What it hammers |
|---|---|
| `field_tests.rs` | every type, nulls, bad buffers, comparison, serialization |
| `tuple_tests.rs` | round-trips, mixed types, malformed sizes |
| `page_tests.rs` | insert/get/delete/update, page-full, out-of-bounds |
| `lru_tests.rs` | eviction order, recency, capacity, removal |
| `buffer_pool_tests.rs` | pinning, dirty pages, flush, reopen persistence |
| `disk_manager_tests.rs` | file I/O, resize past 100 pages, deleted-offset reuse |
| `integration.rs` | full close/reopen, corruption detection |

```bash
cargo test                      # everything
cargo test --test page_tests    # one module
```

---

## The road ahead

Part 1 gave us bytes and pages. **Part 2 makes it a database:**

- **RID** — a record's address (which page, which slot)
- **Column** — typed schema metadata
- **TableHeap** — tuples spread across pages, linked by `next_page_id`
- **TableIterator** — scan every row in a table
- **BPlusTreeIndex** — find rows without scanning everything
- **Catalog** — the registry that ties it all together

Then, maybe, a query engine. One layer at a time.

---

## Repository layout

```
DB_Engine/
├── Cargo.toml
├── main.rs                    # demo
├── src/
│   ├── lib.rs
│   └── storage/
│       ├── page/    → Field · Tuple · Page
│       ├── buffer/  → BufferPoolManager · LRUReplacement
│       └── disk/    → DiskManager
└── tests/           → one file per module + integration.rs
```
