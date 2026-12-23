# `bp create`

:::implemented

Everything on this page works as described.

:::

```
bp create <member>... [-b <branch>] [--id <id> | --here] [--new-branch | --existing-branch]
          [--no-fetch] [--no-scripts]
```

## Flags

| flag | default | what it does |
| --- | --- | --- |
| `-b`, `--branch <branch>` | — | The branch for every member that does not carry its own. Applied at this moment and **not remembered**: a plane has no branch. |
| `--id <id>` | a generated `bp-<hex8>` | The plane id, which is also its directory name. |
| `-c`, `--here` | — | Make the plane in the current directory, named after it. Cannot be combined with `--id`. |
| `--new-branch` | — | The branch must not already exist. Fails if it does. |
| `--existing-branch` | — | The branch must already exist. Fails if it does not. |
| `--no-fetch` | fetch first | Skip the fetch of every owned project. |
| `--no-scripts` | run them | Do not run `post_worktree_create` scripts. |

## Output

Exit `0`.

```
$ bp create @api @web -b feat-login
```
```
bp-a3f9c2e1  ~/planes/bp-a3f9c2e1

  @api  feat-login  created  acme/api
  @web  feat-login  created  acme/web
```

Exit `0`.

```
$ bp create @api ~/projects/bitplane -b feat-login
```
```
bp-7c1e0d44  ~/planes/bp-7c1e0d44

  @api                             feat-login  created               acme/api
  /Users/alfonz/projects/bitplane  feat-login  created (new branch)  projects/bitplane
```

## Examples

### The id is already taken

Exit `2`.

```
$ bp create @api -b feat-login --id auth-work
```
```
error[plane_id_in_use]: auth-work exists but was never completed

remedy: Nothing in it is yours; run bp destroy -p auth-work to clear it.
```

### Making the plane where you stand

Exit `0`.

```
$ bp create @api -b feat-login --here
```
```
auth-work  ~/planes/auth-work

  @api  feat-login  created  acme/api
```

### The directory is not empty

Exit `2`.

```
$ bp create @api -b feat-login --here
```
```
error[plane_dir_not_empty]: ~/planes/auth-work is not empty

remedy: --here needs an empty directory; empty it, or run bp create without --here.
```

### git is too old

Exit `4`.

```
$ bp create @api -b feat-login
```
```
error[git_too_old]: git 2.35.9 is too old; bitplane requires git 2.36 or newer

remedy: Upgrade git to 2.36 or newer.
```

### A member fails partway through

Exit `1`.

```
$ bp create @api @web @docs -b feat-login
```
```
error[create_aborted]: create did not finish; bp-a3f9c2e1 was removed

  @web  failed: git worktree add exited 128: fatal: invalid reference: feat-login

remedy: Nothing was left behind. Fix what the rows report, then run bp create again.
```

Exit `1`.

```
$ bp create @api @web @docs -b feat-login --here
```
```
error[create_aborted]: create did not finish; auth-work was emptied

  @web  failed: git worktree add exited 128: fatal: invalid reference: feat-login

remedy: Nothing was left behind. Fix what the rows report, then run bp create again.
```

### Ctrl-C

Exit `130`.

```
$ bp create @api @web @docs -b feat-login
^C
```
```
bp-a3f9c2e1  ~/planes/bp-a3f9c2e1

  @api   feat-login  removed  acme/api
  @web   -           skipped: interrupted  acme/web
  @docs  -           skipped: interrupted  acme/docs
```
