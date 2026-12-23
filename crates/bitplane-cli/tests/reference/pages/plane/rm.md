# `bp rm`

:::implemented

Everything on this page works as described.

:::

```
bp rm <member>... [-p <plane>] [--waive <reason>]... [--no-scripts]
```

## Flags

| flag | default | what it does |
| --- | --- | --- |
| `-p`, `--plane <id>` | the plane containing the current directory | Which plane to remove from. |
| `--waive <reason>` | — | Accept one refusal reason, for this invocation. Repeatable. See waivers. |
| `--no-scripts` | run them | Do not run `pre_worktree_remove` scripts. |

## What it does

### Branch deletion

Exit `0`.

```
$ bp rm ~/projects/bitplane
```
```
bp-a3f9c2e1  ~/planes/bp-a3f9c2e1

  /Users/alfonz/projects/bitplane  feat-login  removed  projects/bitplane (branch kept)
```

## Output

Exit `0`.

```
$ bp rm @docs
```
```
bp-a3f9c2e1  ~/planes/bp-a3f9c2e1

  @docs  feat-login  removed  acme/docs (branch deleted)
```

Exit `0`.

```
$ bp rm @docs
```
```
bp-a3f9c2e1  ~/planes/bp-a3f9c2e1

  @docs  -  already gone  -
```

## Examples

### Refused

Exit `1`.

```
$ bp rm @api @web
```
```
error[refused]: refusing to remove 2 of 2 members from bp-a3f9c2e1: they have work that would be lost

  @api  feat-login has uncommitted changes
  @web  feat-login has untracked files

remedy: Inspect the members listed. Re-run with --waive uncommitted --waive untracked to accept losing that work.
```

### Waived

Exit `0`.

```
$ bp rm @api @web --waive uncommitted --waive untracked
```
```
bp-a3f9c2e1  ~/planes/bp-a3f9c2e1

  @api  feat-login  removed  acme/api (branch deleted, waived: uncommitted)
  @web  feat-login  removed  acme/web (branch deleted, waived: untracked)
```
