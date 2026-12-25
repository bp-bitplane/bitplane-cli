# bitplane

The `bp` CLI: creates and removes planes, which are named sets of git worktrees.

Before changing a command, its flags or its output, read [CONTRIBUTING.md](CONTRIBUTING.md): the reference pages are executable tests, and a new command or example needs a case.

## Agent skills

### Issue tracker

GitHub issues across the `bp-bitplane` repos, collected on org Project #1; cross-cutting work goes in `bitplane-protocol`. See `docs/agents/issue-tracker.md`.

### Domain docs

The docs and glossary are in `bitplane-docs`. See `docs/agents/domain.md`.

### Reference docs

One page per command under `docs/cli/reference/` in [bitplane-docs](https://github.com/bp-bitplane/bitplane-docs), written ahead of the code. Each carries a status admonition under its `# ` heading: `:::implemented`, `:::in-progress` (body names what is missing) or `:::not-implemented`.

Shipping a feature includes a `bitplane-docs` PR that updates its page and the page's admonition.

The tests run a copy of the pages' examples: see `crates/bitplane-cli/tests/reference/AGENTS.md`.
