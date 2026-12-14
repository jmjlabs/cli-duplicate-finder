# cli-duplicate-finder

A fast duplicate file scanner in Rust using a two-phase pipeline: `O(1)` filesystem metadata size grouping followed by streaming 64 KiB SHA-256 content hashing only for size-colliding candidates.

---

## Architecture

```text
  target dirs --> [ Phase 1: Metadata Walk (symlink_metadata) ]
                          |  Groups paths by exact byte size (skipping symlinks & < min_size)
                          v
                 [ Discard unique sizes (len < 2) ]  <-- Eliminates ~95% of disk reads
                          |
                          v
                 [ Phase 2: Streaming SHA-256 (64 KiB chunks) ]
                          |  Groups identical digests -> Vec<DuplicateGroup>
                          v
                 [ Sort by Reclaimable Bytes (desc) ] -> Report -> stdout
```

---

## Module Responsibilities

| File | Responsibility |
| --- | --- |
| `src/lib.rs` | Size-grouping walker (`collect_by_size`), streaming `sha256_file`, and `find_duplicates` pipeline. |
| `src/main.rs` | `clap` CLI (`--min-size`, target paths) and reclaimable-space summary reporter. |
| `tests/cli.rs` | Integration test verifying duplicate detection and reclaimable byte calculation. |

---

## Design Decisions & Trade-Offs

- **Size Pre-Filtering Before Hashing:** Two files with different byte lengths can never be duplicates. Filtering unique sizes eliminates the vast majority of disk I/O before SHA-256 ever opens a file.
- **Symlink Avoidance (`symlink_metadata`):** Prevents symlink loops and avoids reporting a symlink as a duplicate copy of its target.
- **Ranked by Reclaimable Space:** Sorting groups by `size * (count - 1)` puts the highest-impact cleanup opportunities at the top.

---

## Complexity & Performance Profile

| Metric | Complexity / Value | Notes |
| --- | --- | --- |
| Phase 1 (Walk) | `O(F)` | Metadata stat per file `F`. |
| Phase 2 (Hash) | `O(C)` | Reads only `C` bytes belonging to size-colliding files in 64 KiB RAM. |

---

## Usage & Testing

```bash
cargo build --release
./target/release/cli-duplicate-finder ~/Downloads
./target/release/cli-duplicate-finder --min-size 1048576 /data

make test && make lint
```

---

## Key Engineering Learnings

- **Metadata First, Content Second:** Avoiding unnecessary file opens turns a multi-minute full-disk hash scan into a sub-second operation on typical developer workspaces.
- **Streaming Digests Prevent OOM:** Feeding fixed 64 KiB chunks into `Sha256::update` hashes multi-gigabyte ISOs or videos with constant memory.
