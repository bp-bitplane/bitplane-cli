# `bp show`

:::implemented

Everything on this page works as described.

:::

```
bp show [-p <plane>] [--health none|cheap|full]
```

## Flags

| flag | default | what it does |
| --- | --- | --- |
| `-p`, `--plane <id>` | the plane containing the current directory | Which plane to show. |
| `--health <level>` | `cheap` | `none`, `cheap` or `full`. See health levels. |

## Output

Exit `0`.

```
$ bp show
```
```
bp-a3f9c2e1
  directory  ~/planes/bp-a3f9c2e1
  created    2026-09-21 14:03
  members    3

  @api                             feat-login  acme/api
  @web                             feat-login  acme/web
  /Users/alfonz/projects/bitplane  main        projects/bitplane
```

## Examples

### There is no plane here

Exit `2`.

```
$ bp show
```
```
error[plane_not_found]: no plane contains /Users/alfonz/src

remedy: cd into a plane, or name one with --plane.
```

### The plane has a finding

Exit `3`.

```
$ bp show -p auth-work
```
```
auth-work
  directory  ~/planes/auth-work
  created    2026-09-18 09:41
  members    2
  health     broken

  @api  feat-login  acme/api
  @web  -           acme/web   worktree missing

findings
  @web  the worktree at acme/web is not there
        bp rm @web drops it; bp add @web:<branch> puts it back
```

### The plane was moved outside `bp`

Exit `3`.

```
$ bp show -p auth-work
```
```
auth-work
  directory  ~/planes/auth-work
  created    2026-09-18 09:41
  members    2
  health     broken

  @api  feat-login  acme/api
  @web  feat-login  acme/web

findings
  plane.toml says bp-a3f9c2e1; this directory is auth-work
  the plane was moved outside bp, or a rename was interrupted; bp repair reconnects the worktrees and settles the id
```
