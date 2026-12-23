# `bp add`

:::implemented

Everything on this page works as described.

:::

```
bp add <member>:<branch>... [-p <plane>] [-b <branch>]
       [--new-branch | --existing-branch] [--no-fetch] [--no-scripts]
```

## Flags

| flag | default | what it does |
| --- | --- | --- |
| `-p`, `--plane <id>` | the plane containing the current directory | Which plane to add to. |
| `-b`, `--branch <branch>` | — | The branch for every member that does not carry its own. |
| `--new-branch` | — | The branch must not already exist. |
| `--existing-branch` | — | The branch must already exist. |
| `--no-fetch` | fetch first | Skip the fetch of every owned project being added. |
| `--no-scripts` | run them | Do not run `post_worktree_create` scripts. |

## Output

Exit `0`.

```
$ bp add @docs:feat-login
```
```
bp-a3f9c2e1  ~/planes/bp-a3f9c2e1

  @docs  feat-login  created  acme/docs
```

## Examples

### The member is already in the plane

Exit `2`.

```
$ bp add @api:feat-other
```
```
error[duplicate_member]: @api is already a member of bp-a3f9c2e1

remedy: Run bp rm @api, then bp add @api:<branch>.
```

### Another `bp` holds the plane

Exit `5`.

```
$ bp add @docs:feat-login
waiting for bp-a3f9c2e1…
```
```
error[lock_timeout]: timed out waiting for the lock on ~/planes/bp-a3f9c2e1/.bitplane/lock

  ~/planes/bp-a3f9c2e1/.bitplane/lock  is locked by another process

remedy: Another bitplane process holds it; retry once that one finishes.
```
