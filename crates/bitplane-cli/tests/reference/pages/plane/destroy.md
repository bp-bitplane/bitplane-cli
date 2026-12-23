# `bp destroy`

:::implemented

Everything on this page works as described.

:::

```
bp destroy [-p <plane>] [--waive <reason>]... [--no-scripts]
```

## Flags

| flag | default | what it does |
| --- | --- | --- |
| `-p`, `--plane <id>` | the plane containing the current directory | Which plane to destroy. |
| `--waive <reason>` | — | Accept one refusal reason, for this invocation. Repeatable. See waivers. |
| `--no-scripts` | run them | Do not run `pre_worktree_remove` scripts. |

## Output

Exit `0`.

```
$ bp destroy
```
```
bp-a3f9c2e1  ~/planes/bp-a3f9c2e1

  @api                             feat-login  removed       acme/api (branch deleted)
  @web                             feat-login  removed       acme/web (branch deleted)
  /Users/alfonz/projects/bitplane  feat-login  removed       projects/bitplane (branch kept)
  @docs                            -           already gone  -

destroyed bp-a3f9c2e1
```

## Examples

### Refused

Exit `1`.

```
$ bp destroy
```
```
error[refused]: refusing to destroy bp-a3f9c2e1: 2 of 3 members have work that would be lost

  @api  feat-login has uncommitted changes
  @api  feat-login has commits that are not on origin
  @web  feat-login has untracked files

remedy: Inspect the members listed. Re-run with --waive uncommitted --waive untracked --waive unpushed to accept losing that work.
```

### A plane that was never finished being created

Exit `0`.

```
$ bp destroy -p auth-work
```
```
auth-work  ~/planes/auth-work

  @api  feat-login  removed  acme/api (branch deleted)

destroyed auth-work (create had never completed)
```
