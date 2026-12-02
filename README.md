# Doublets

[![CI/CD Pipeline](https://github.com/linksplatform/doublets-rs/actions/workflows/release.yml/badge.svg?branch=main)](https://github.com/linksplatform/doublets-rs/actions/workflows/release.yml?query=branch%3Amain)
[![Crates.io](https://img.shields.io/crates/v/doublets.svg)](https://crates.io/crates/doublets)
[![License](https://img.shields.io/badge/license-Unlicense-blue.svg)](https://github.com/linksplatform/doublets-rs/blob/main/LICENSE)

LinksPlatform's Rust implementation of Doublets (associative storage links).

Rust port of [Data.Doublets](https://github.com/linksplatform/Data.Doublets) library.

## Overview

Doublets is an associative data structure that represents a link store where each link consists of:
- **Index** - unique identifier of the link
- **Source** - the link's source (can reference itself or another link)
- **Target** - the link's target (can reference itself or another link)

This simple yet powerful structure can represent any data model, from traditional key-value pairs to complex graph structures. Doublets provide a unified approach to data storage with constant-time lookup operations using size-balanced trees.

### Key Features

- **File-mapped storage** - data persists directly to disk using memory-mapped files
- **Generic link types** - supports any unsigned integer type (`u8`, `u16`, `u32`, `u64`, `usize`)
- **Two storage modes**:
  - `unit::Store` - combined data and index storage in a single memory region
  - `split::Store` - separated data and index storage for optimized memory layouts
- **Thread-safe** - `Send` and `Sync` implementations for concurrent access
- **Query system** - flexible pattern matching using `any` constants
- **FFI bindings** - C-compatible foreign function interface for cross-language integration

## Deletion and release

`delete*` methods retain automatic endpoint reset as a checked convenience.
For an already reset live link, `doublets::mem::Release::release` releases its
slot without another update. `CheckedRelease` offers the same release-only
behavior in decorator stacks; adding `NonNullContentsLinkDeletionResolver`
explicitly enables resetting. An unsafe primitive is available to callers that
can guarantee the release contract. Incoming references remain valid in both
layouts, including after address reuse. See [deletion and release](docs/deletion.md)
for contracts, examples, callbacks and usage policies.

## Checked and unchecked mutation

The safe `update*` and `delete*` methods of both stores reject a missing address
with `Error::NotExists`. They leave the store unchanged and make no callback.
That check is the explicit `decorators::CheckedMutation` adapter. A caller that
already guarantees a live address can omit it by calling
`unsafe doublets::mem::UncheckedMutation::update_unchecked` and
`Release::release_unchecked`. To ignore a missing deletion instead of returning
an error, add `NonExistentDeletionResolver`; it never swallows unrelated errors.
See [checked and unchecked mutation](docs/mutation.md) for the preconditions and
the routes.

## Installation

Run `cargo add doublets`, or add to your `Cargo.toml`:

```toml
[dependencies]
doublets = "0.23.0"
```

Use stable Rust 1.85 or newer. The repository's `rust-toolchain.toml` selects the
stable channel, and the crate declares `rust-version = "1.85"` in
`doublets/Cargo.toml`.

```bash
rustup toolchain install stable
cargo +stable build
```

For source checkouts, standalone FFI builds, and troubleshooting older nightly
dependency errors, see [Stable Rust Support](STABLE_RUST.md). If a project still
resolves a 2022 pre-release and reports `unresolved import thiserror` from
[issue 18](https://github.com/linksplatform/doublets-rs/issues/18), follow the
[crates.io upgrade steps](STABLE_RUST.md#cratesio-releases-and-issue-18).

To depend on the current Git source instead of a crates.io release:

```toml
[dependencies]
doublets = { git = "https://github.com/linksplatform/doublets-rs", branch = "main" }
```

Both sources build on stable Rust. If a Git dependency still reports the old
`impl Trait` or unknown-feature errors from
[issue 19](https://github.com/linksplatform/doublets-rs/issues/19), follow the
[Git dependency troubleshooting steps](STABLE_RUST.md#git-dependencies-and-issue-19).

## Example

Basic CRUD operations with doublets:

```rust
use doublets::{mem, unit, Doublets, DoubletsExt, Link, Links};
use data::Flow;

fn main() -> Result<(), doublets::Error<usize>> {
    // Use file as persistent storage for doublets
    let mem = mem::FileMapped::from_path("db.links")?;
    let mut store = unit::Store::<usize, _>::new(mem)?;

    // Create a point link (a link that references itself as both source and target)
    // Point: 1 -> (1, 1)
    let point = store.create_point()?;
    println!("Created point: {}", point);

    // Create a regular link with explicit source and target
    // Link: 2 -> (1, 1)
    let link = store.create_link(point, point)?;
    println!("Created link: {}", link);

    // The `any` constant matches any link in queries
    let any = store.constants().any;

    // Count all links in the store
    println!("Total links: {}", store.count());

    // Iterate over all links using pattern [any, any, any]
    println!("All links:");
    store.each_iter([any, any, any]).for_each(|link| {
        println!("  {}: {} -> {}", link.index, link.source, link.target);
    });

    // Query links by source: find all links where source = point
    println!("Links with source = {}:", point);
    store.each_iter([any, point, any]).for_each(|link| {
        println!("  {}: {} -> {}", link.index, link.source, link.target);
    });

    // Update a link: change the target
    let updated = store.update(link, point, link)?;
    println!("Updated link {} to target {}", link, updated);

    // Delete a link with a callback handler
    store.delete_with(link, |before, after| {
        println!("Deleted: {:?} => {:?}", before, after);
        Flow::Continue
    })?;

    // Clean up: delete all remaining links
    store.delete_all()?;

    Ok(())
}
```

### Using In-Memory Storage

For testing or temporary data, you can use heap-allocated memory instead of file storage:

```rust
use doublets::{mem, unit, Doublets, Links};

fn main() -> Result<(), doublets::Error<usize>> {
    // Use global allocator for in-memory storage
    let mem = mem::Global::new();
    let mut store = unit::Store::<usize, _>::new(mem)?;

    // Create some links
    for i in 0..100 {
        store.create_point()?;
    }

    println!("Created {} links", store.count());
    Ok(())
}
```

### Using Split Storage

Split storage separates data and index trees for potentially better cache utilization:

```rust
use doublets::{split::Store, Doublets, Links};
use mem::Global;

fn main() -> Result<(), doublets::Error<usize>> {
    let mut store = Store::<usize, _, _>::new(Global::new(), Global::new())?;

    // Create 1 million point links
    for _ in 0..1_000_000 {
        store.create_point()?;
    }

    println!("Total links: {}", store.count());
    Ok(())
}
```

Like the C# `SplitMemoryLinks` (`useLinkedList: true`), `split::Store` keeps the
links of each internal source in a linked list by default: attaching and
detaching a link is O(1), and `[any, source, any]` queries return links in
insertion order. `split::TreeStore` (`USE_LIST = false`) uses a size-balanced
sources tree instead. The two modes write different index metadata, so open an
existing index memory with the mode that created it (`split::TreeStore` for
files written by `doublets` 0.22 or earlier).

## API Overview

### Core Traits

| Trait | Description |
|-------|-------------|
| `Links<T>` | Low-level CRUD operations with handlers |
| `Doublets<T>` | High-level operations with ergonomic API |
| `DoubletsExt<T>` | Iterator extensions and parallel processing |

### Main Types

| Type | Description |
|------|-------------|
| `Link<T>` | A triplet of (index, source, target) |
| `Doublet<T>` | A pair of (source, target) without index |
| `unit::Store` | Combined memory layout storage |
| `split::Store` | Separated memory layout storage (sources linked list) |
| `split::TreeStore` | Separated memory layout storage (sources tree) |
| `Error<T>` | Error type for link operations |

### Key Operations

```rust
// Create operations
store.create()?;                      // Create empty link
store.create_point()?;                // Create self-referencing link
store.create_link(source, target)?;   // Create link with source and target

// Read operations
store.count();                        // Count all links
store.count_by([any, source, any]);   // Count by pattern
store.get_link(index);                // Get link by index
store.search(source, target);         // Find link by source and target
store.iter();                         // Iterate all links
store.each_iter(query);               // Iterate by pattern

// Update operations
store.update(index, source, target)?; // Update link

// Delete operations
store.delete(index)?;                 // Delete link
store.delete_all()?;                  // Delete all links
```

### Decorators

Decorators are included in `doublets::decorators` and need no optional feature
flags or additional dependency. Use the builder below or each type's `new(store)`
constructor.

Optional policy layers, ported from `Platform.Data.Doublets`. Each one is a generic
struct that owns the store below it, so a chosen stack is a single concrete type that the
optimiser fuses into one `create` / `update` / `delete` / `each`:

```rust
use doublets::{decorators::{DecoratorsExt, Resolve}, mem, unit, Doublets};

fn main() -> Result<(), doublets::Error<usize>> {
    let mut store = unit::Store::<usize, _>::new(mem::Global::new())?
        .with_uniqueness(Resolve)
        .with_usages_validation();

    let a = store.create_point()?;
    let b = store.create_point()?;

    // Creating the same doublet twice returns the existing link instead of a duplicate.
    assert_eq!(store.create_link(a, b)?, store.create_link(a, b)?);
    Ok(())
}
```

| Decorator | Builder method | Create | Update | Delete | Each |
|---|---|:--:|:--:|:--:|:--:|
| `UniquenessValidator` | `with_uniqueness(Validate)` | | ● | | |
| `UniquenessResolver` | `with_uniqueness(Resolve)` | | ● | | |
| `CascadeUniquenessAndUsagesResolver` | `with_uniqueness(CascadeResolve)` | | ● | ● | |
| `UsagesValidator` | `with_usages_validation()` | | ● | ● | |
| `CascadeUsagesResolver` | `with_cascade_usages_resolution()` | | | ● | |
| `InnerReferenceExistenceValidator` | `with_inner_reference_existence_validation()` | | ● | ● | ● |
| `ItselfConstantToSelfReferenceResolver` | `with_itself_constant_resolution()` | | ● | | ● |
| `NullConstantToSelfReferenceResolver` | `with_null_constant_resolution()` | ● | ● | | |
| `NonExistentDependenciesCreator` | `with_non_existent_dependencies_creation()` | | ● | | |
| `NonNullContentsLinkDeletionResolver` | `with_non_null_contents_deletion_resolution()` | | | ● | |
| `LoggingDecorator` | `with_logging(writer)` | ● | ● | ● | |
| `NoExceptionsDecorator` | `with_no_exceptions()` | ● | ● | ● | ● |

See `doublets/examples/uniqueness.rs` for a before/after comparison.

Each layer checks only its own contract. The uniqueness resolvers do not check that
an updated address exists, so updating a missing link to a pair that is already
stored reports that link instead of failing. Add
`.with_inner_reference_existence_validation()` after the resolver in the builder
chain, or call `try_get_link(index)?` first, when you want `Error::NotExists`. See
[updates through the uniqueness resolvers](docs/mutation.md#updates-through-the-uniqueness-resolvers).

The former `doublets-decorators` compatibility package has been removed. Import
its implementations directly from `doublets::decorators`: `UniqueValidator` becomes
`UniquenessValidator`, `UniqueResolver` becomes `UniquenessResolver`,
`CascadeUniqueResolver` becomes `CascadeUniquenessAndUsagesResolver`, and
`NonNullDeletionResolver` becomes `NonNullContentsLinkDeletionResolver`.
`UsagesValidator` and `CascadeUsagesResolver` keep their names. All six retain
their constructors, composition, and `Flow` callback behavior. If you relied on
the old package enabling `full` transitively, enable `full` on your `doublets`
dependency to retain those optional optimizations.

### Transactions

`TransactionsDecorator` groups writes into a transaction with explicit commit or
rollback. Dropping an unfinished handle restores the original graph:

```rust
use doublets::{decorators::{DecoratorsExt, MemoryTransitionLog}, mem, unit, Doublets};

fn main() -> Result<(), doublets::Error<usize>> {
    let mut store = unit::Store::<usize, _>::new(mem::Global::new())?
        .with_transactions(MemoryTransitionLog::default())?;
    let mut tx = store.begin_transaction()?;
    let point = tx.create_point()?;
    tx.commit()?;
    assert!(store.exist(point));
    Ok(())
}
```

For durable recovery, use `FileTransitionLog::<usize>::open("db.transactions")`
with your persistent raw store. Construction recovers the matching journal,
undoing an interrupted transaction and replaying committed state even if the
store did not flush. Each write records a `Transition` with its kind and before/
after links; `Transition::apply` and `Transition::revert` work on raw stores.

Because store callbacks run after mutation, begin and commit also persist complete
graph snapshots. They use O(number of links) space, and journals grow without automatic
retention. Restoration uses O(number of links + highest address) store operations,
plus sorting and backend index costs. File records
are checksummed and synchronized on each append; torn final records are discarded,
while complete corruption and address narrowing are errors.

The store and its journal must be exclusively owned and paired. Recovery requires
a structurally readable store; it cannot repair a torn backend tree-index write.
Use a handle for compound helpers and place policy decorators around that handle,
so all policy writes are recorded and recovery can restore raw addresses. Nested
transactions are rejected. A commit I/O error has an indeterminate outcome until
recovery and blocks further writes. Drop-time rollback failures are available via
`rollback_error()`. Diagnostics can be enabled with `set_tracing(true)`.

Run `cargo run -p doublets --example transactions` for commit, policy composition
and rollback in one example.

### Sequences and Unicode strings

`doublets::sequences` provides the store-backed converter pipeline from
`Platform.Data.Doublets.Sequences` 0.6.5. It is available with all feature
configurations and adds no dependencies. Use `converters`, `walkers` and
`unicode` submodules or import their types directly from `sequences`.

The pipeline stores each UTF-16 code unit as `(raw number, symbol marker)`,
pairs adjacent symbols into a balanced sequence, and wraps the root as
`(root, sequence marker)`. The sequence marker represents the empty string.
Supply your own marker addresses and enable external references when opening
the store with `LinksConstants::external()`.

See [`doublets/examples/unicode_strings.rs`](doublets/examples/unicode_strings.rs)
for a complete encoding, decoding and caching example:

```bash
cargo run -p doublets --example unicode_strings
```

The character converters use `u16`, matching C# `char`. String conversion uses
UTF-16, including surrogate pairs; `convert_utf16` methods also preserve lone
surrogates that cannot form a Rust `String`. Numeric overflow, missing links,
wrong markers and cyclic sequences return typed errors. The sequence walker
offers both a lazy iterator and a collected result, preserves repeated subtrees,
and uses a heap stack. Clear conversion caches when modifying or deleting their
underlying links.

## Architecture

```
doublets-rs/
├── doublets/           # Core library
│   ├── src/
│   │   ├── data/       # Core data structures (Link, Doublet, traits)
│   │   └── mem/        # Memory management and storage
│   │       ├── unit/   # Combined storage implementation
│   │       └── split/  # Split storage implementation
│   └── benches/        # Performance benchmarks
├── doublets-ffi/       # Unpublished compatibility facade and macro tools
└── integration/        # Integration tests
```

## Features

| Feature | Description |
|---------|-------------|
| `platform` (default) | Core platform types and traits |
| `mem` | Memory management utilities |
| `num` | Numeric utilities |
| `data` | Re-exports from `platform-data` |
| `rayon` | Parallel iteration support |
| `small-search` | Stack-allocated buffers for small queries |
| `full` | All features enabled |

## Performance

The library is optimized for high-throughput operations:

- **Size-balanced trees** for O(log n) search, insert, and delete operations
- **Memory-mapped files** for efficient disk I/O
- **Optional parallel iteration** with rayon feature
- Benchmarks show creation of 1 million points in ~1 second on modern hardware

Run benchmarks:

```bash
cargo bench --all-features
```

## Related Projects

- [Data.Doublets](https://github.com/linksplatform/Data.Doublets) - C# implementation
- [Comparisons.SQLiteVSDoublets](https://github.com/linksplatform/Comparisons.SQLiteVSDoublets) - Performance comparison with SQLite

## Documentation

- [API Documentation](https://docs.rs/doublets) (when published)
- [LinksPlatform Overview](https://github.com/linksplatform)

## Dependencies

- [platform-num](https://crates.io/crates/platform-num) - Link reference numeric traits
- [platform-data](https://crates.io/crates/platform-data) - Core data types
- [platform-mem](https://crates.io/crates/platform-mem) - Memory abstractions
- [platform-trees](https://crates.io/crates/platform-trees) - Tree implementations

## Support

- Ask questions at [stackoverflow.com/tags/links-platform](https://stackoverflow.com/tags/links-platform) (use tag `links-platform`)
- Join our [Discord server](https://discord.gg/eEXJyjWv5e) for real-time support
- Open issues on [GitHub](https://github.com/linksplatform/doublets-rs/issues)

## License

This project is released into the public domain under the [Unlicense](LICENSE).

## FFI and package publishing

The single public package is `doublets`; `doublets-rs` is the repository name.
Enable its `ffi` feature for `doublets::ffi` and native C exports. See the
[FFI build and migration guide](docs/ffi.md) for commands, library names, and
trusted publishing setup. The support packages are unpublished.
