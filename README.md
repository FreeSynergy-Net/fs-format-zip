# fs-format-zip

`fs-format-zip`: the ZIP format of FreeSynergy. First head: the reading side. The bytes of a zip in, its entries out in memory; every bound (entry count, names, nested archives, ratio, the real unpacked size, no zip64, no encryption) is checked by the one archive guard (`fs-lib-archive-guard`) before a byte is read, and the bounds are the one `Limits` value of the guard.

The writer, the kind `zip-archive` (extends the host kind `archive`, with its own closed method field) and the directory entry follow; see CHECKLIST.md.

Written with AI assistance (Claude), reviewed by the maintainers.
