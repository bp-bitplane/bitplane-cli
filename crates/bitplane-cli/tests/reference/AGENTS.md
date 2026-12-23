# Reference test pages

`pages/` holds the examples of the CLI reference, one file per page. `tests/reference.rs` runs each one against `bp`.

The published reference is `docs/cli/reference/` in [bitplane-docs](https://github.com/bp-bitplane/bitplane-docs); these files copy only what the tests read:

- the status admonition
- the synopsis
- the rows of the flags table
- the section headings, which `cases.rs` finds each example by
- the exit code, `$ bp …` command and output of each example

Nothing keeps the two in step automatically. When you change a file here, make the same change on the published page in a `bitplane-docs` PR, and the other way round.
