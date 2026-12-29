# Open work – fs-format-zip

- [x] The writer (`write`): entries in, zip bytes out; the finished zip passes the guard with the same `Limits`; deterministic bytes (fixed times, entry order, fixed level, rows write twice and compare); deflate, stored for already compressed media; no encryption, no zip64. STILL OPEN: the level as a setting, a per-entry method field with the kind.
- [ ] The kind `zip-archive` extending the host kind `archive` (entries as members with the member keys), with its OWN closed method field (IANA content-coding words where they fit); waits for the host base kind.
- [ ] The `Format` trait implementation of `fs-core-format` and the directory entry `application/zip` (`.zip`, magic `PK\x03\x04`, family archive).
- [ ] `zip` crate: the guard and `fs-format-odf` use major 2; raise all three to the current upstream major in ONE wave.
- [ ] Security rows from two advisors for every head; rows for a bomb, a path escape, a duplicate, an overlong name, zip64, an encrypted entry.
- [ ] Level as a setting (default best).
- [ ] A row that pins the exact bytes of a small zip (A3 K3: deterministic holds per locked deflate backend); needs a local test run to read the bytes, take it with the first full local test run
