# `bp list`

:::implemented

Everything on this page works as described.

:::

```
bp list [--health none|cheap|full]
```

## Flags

| flag | default | what it does |
| --- | --- | --- |
| `--health <level>` | `cheap` | How hard to look. `none`, `cheap` or `full`. |

## Output

Exit `0`.

```
$ bp list
```
```
auth-work    ~/planes/auth-work    created 2026-09-18
  @api   feat-login
  @web   feat-login

bp-a3f9c2e1  ~/planes/bp-a3f9c2e1  created 2026-09-21
  @api                             feat-x
  /Users/alfonz/projects/bitplane  main
```

## Examples

### Everything is fine

Exit `0`.

```
$ bp list
```
```
bp-a3f9c2e1  ~/planes/bp-a3f9c2e1  created 2026-09-21
  @api  feat-login
  @web  feat-login
```

### Something has drifted

Exit `3`.

```
$ bp list
```
```
auth-work    ~/planes/auth-work    created 2026-09-18
  @api   feat-login
  @web   -                         worktree missing

bp-7c1e0d44  ~/planes/bp-7c1e0d44  created 2026-09-21
  create never completed, started 3 days ago

broken.plane  ~/planes/broken.plane
  ~/planes/broken.plane/plane.toml: unknown key "status"
```
