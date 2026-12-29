# Changelog

## Unreleased

- BREAKING inside the unreleased writer: `write` returns `WriteProblem` (`Refused(Refusal)` carries the guard's words, `DirectoryWithBytes`, `Container(Stage)` names the stage of the container writer, no more guard words faked for it). A name ending in `/` with bytes is refused. The stored endings are data (`data/stored-endings.txt`). A very compressible entry can trip the ratio bound on the writer's own zip: documented, fail closed.
- The writing side (`write`): entries in, the bytes of a zip out, deterministic, deflate or stored for compressed media, checked by the guard with the same bounds.

## 0.1.0

- First version: the reading side of the ZIP format (`read`: the bytes of a zip in, its entries out in memory, checked by the one archive guard first).
