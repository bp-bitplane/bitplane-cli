# bitplane

## Agent skills

### Issue tracker

GitHub issues across the `bp-bitplane` repos, collected on org Project #1; cross-cutting work goes in `bitplane-protocol`. See `docs/agents/issue-tracker.md`.

### Domain docs

The docs and glossary are in `bitplane-docs`; ADRs are in `docs/adr/`. See `docs/agents/domain.md`.

### Reference docs

One page per command under `docs/cli/reference/` in [bitplane-docs](https://github.com/bp-bitplane/bitplane-docs), written ahead of the code. Each carries a status admonition under its `# ` heading: `:::implemented`, `:::in-progress` (body names what is missing) or `:::not-implemented`.

Shipping a feature includes a `bitplane-docs` PR that updates its page and the page's admonition.

The tests run a copy of the pages' examples: see `crates/bitplane-cli/tests/reference/AGENTS.md`.
