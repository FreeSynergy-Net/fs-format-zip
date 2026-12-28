# Open work – fs-format-zip

- [ ] The writer: entries in, zip bytes out, the same refusals (the written zip passes the guard again); deterministic bytes (fixed times, entry order, fixed level; a row writes twice and compares); deflate, stored for already compressed media; no encryption, no zip64; ONE `Limits` value for reader and writer.
- [ ] The kind `zip-archive` extending the host kind `archive` (entries as members with the member keys), with its OWN closed method field (IANA content-coding words where they fit); waits for the host base kind.
- [ ] The `Format` trait implementation of `fs-core-format` and the directory entry `application/zip` (`.zip`, magic `PK\x03\x04`, family archive).
- [ ] `zip` crate: the guard and `fs-format-odf` use major 2; raise all three to the current upstream major in ONE wave.
- [ ] Security rows from two advisors for every head; rows for a bomb, a path escape, a duplicate, an overlong name, zip64, an encrypted entry.
- [ ] Level as a setting (default best).
