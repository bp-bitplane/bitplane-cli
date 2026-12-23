# `bp status`

:::implemented

Everything on this page works as described.

:::

```
bp status [-p <plane>]
```

## Flags

| flag | default | what it does |
| --- | --- | --- |
| `-p`, `--plane <id>` | the plane containing the current directory | Which plane to report on. |

## Output

Exit `0`.

```
$ bp status
```
```
bp-a3f9c2e1  ~/planes/bp-a3f9c2e1

  @api   feat-login  3 modified, 1 untracked, 2 ahead
  @web   feat-login  clean
  @docs  feat-login  clean, 1 ahead
```

## Examples

### A plane with work in it

Exit `0`.

```
$ bp status
```
```
bp-a3f9c2e1  ~/planes/bp-a3f9c2e1

  @api   feat-login  3 modified, 1 untracked, 2 ahead
  @web   feat-login  clean
```

### A member whose worktree is gone

Exit `3`.

```
$ bp status
```
```
bp-a3f9c2e1  ~/planes/bp-a3f9c2e1

  @api   feat-login  3 modified, 1 untracked
  @web   -           worktree missing

findings
  @web  the worktree at acme/web is not there
        bp rm @web drops it; bp add @web:<branch> puts it back
```

### A detached HEAD

Exit `0`.

```
$ bp status
```
```
bp-a3f9c2e1  ~/planes/bp-a3f9c2e1

  @api  (detached at 9f2c1ab)  clean
```
