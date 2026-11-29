---
bump: minor
---

### Changed
- Update the publicly re-exported `platform-mem` dependency to 0.6. Consumers that import it directly should update their dependency to match.

### Fixed
- Keep new reservations sparse on Unix for file-mapped unit and split stores using native unsigned link references.
- Keep split-store views current if one backing region grows and resizing the other returns an error.
