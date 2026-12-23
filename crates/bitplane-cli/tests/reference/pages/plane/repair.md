# `bp repair`

:::not-implemented

`bp repair` does not exist yet. This page is the specification it is being built
against, not a description of the binary.

:::

```
bp repair [-p <plane>]
```

## Flags

| flag | default | what it does |
| --- | --- | --- |
| `-p`, `--plane <id>` | the plane containing the current directory | Which plane to repair. |

## Output

Exit `0`.

```
$ bp repair
```
```
bp-a3f9c2e1  ~/planes/bp-a3f9c2e1

  @api  feat-login  repaired  acme/api
  @web  feat-login  repaired  acme/web (moved from acme/www)
```

Exit `0`.

```
$ bp repair
```
```
bp-a3f9c2e1  ~/planes/bp-a3f9c2e1

  @api  feat-login  unchanged  acme/api
  @web  feat-login  unchanged  acme/web

nothing to repair
```

## Examples

### A member's worktree is missing entirely

Exit `3`.

```
$ bp repair
```
```
bp-a3f9c2e1  ~/planes/bp-a3f9c2e1

  @api   feat-login  repaired  acme/api
  @docs  -           failed: no worktree found  acme/docs
```
