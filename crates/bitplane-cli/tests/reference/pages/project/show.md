# `bp project show`

:::not-implemented

`bp project show` does not exist yet. This page is the specification it is being built
against, not a description of the binary.

:::

```
bp project show <project>
```

## Output

Exit `0`.

```
$ bp project show @codestyle
```
```
@codestyle  owned
  source     git@gitlab.com:acme/codestyle.git
  directory  ~/.local/share/bitplane/projects/codestyle
  repo       ~/.local/share/bitplane/projects/codestyle/repo.git
  default    main
  fetched    2026-09-21 09:14

scripts
  link-alfonz  ln -s ../../.alfonz .alfonz    post_worktree_create
  install      pnpm i && pnpm build           post_worktree_create
  stop-stack   docker compose down            pre_worktree_remove
  reset-db     pnpm db:reset && seed-fixtures

post_worktree_create   link-alfonz, install
pre_worktree_remove    stop-stack
```

## Examples

### An adopted project

Exit `0`.

```
$ bp project show @bitplane
```
```
@bitplane  adopted
  source     /Users/alfonz/projects/bitplane
  directory  ~/.local/share/bitplane/projects/bitplane
  repo       /Users/alfonz/projects/bitplane  (yours; bp writes nothing here)
  default    main
  fetched    nothing to fetch

scripts
  none declared
```
