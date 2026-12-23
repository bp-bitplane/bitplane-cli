# `bp doctor`

:::not-implemented

`bp doctor` does not exist yet. This page is the specification it is being built
against, not a description of the binary.

:::

```
bp doctor [--sweep-source-repos] [--footprint]
```

## Flags

| flag | default | what it does |
| --- | --- | --- |
| `--sweep-source-repos` | off | Ask each source repo what worktrees it thinks it has. One git invocation per repo. |
| `--footprint` | off | List every path `bp` owns, and every mark it has left outside them. |

## Output

Exit `0`.

```
$ bp doctor
```
```
planes    ~/planes
projects  ~/.local/share/bitplane/projects

findings
  ~/planes/bp-7c1e0d44
    claimed 3 days ago; no plane.toml was ever written
    nothing in it is yours; remove the directory

  ~/.local/share/bitplane/projects/codestyle
    holds repo.git but no project.toml, so it is not a project
    bp project add git@gitlab.com:acme/codestyle.git will reuse the objects

2 findings
```

## Examples

### Nothing is wrong

Exit `0`.

```
$ bp doctor
```
```
planes    ~/planes
projects  ~/.local/share/bitplane/projects

no findings
```

### A latched plane

Exit `3`.

```
$ bp doctor
```
```
findings
  auth-work
    create never completed, started 3 days ago
    nothing in it is yours; bp destroy -p auth-work clears it

1 finding
```

### An orphaned branch

Exit `3`.

```
$ bp doctor --sweep-source-repos
```
```
findings
  @api  refs/heads/feat-a
    no worktree and no plane holds this branch
    git -C ~/.local/share/bitplane/projects/api/repo.git branch -D feat-a removes it

1 finding
```

### `--footprint`

Exit `0`.

```
$ bp doctor --footprint
```
```
owned
  ~/planes
  ~/.local/share/bitplane/projects
  ~/.config/bitplane/config.toml

written into repos bp does not own
  ~/projects/bitplane/.git/worktrees/projects-bitplane
```
