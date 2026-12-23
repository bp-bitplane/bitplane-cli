# `bp project rm`

:::not-implemented

`bp project rm` does not exist yet. This page is the specification it is being built
against, not a description of the binary.

:::

```
bp project rm <project>
```

## Output

Exit `0`.

```
$ bp project rm @codestyle
```
```
removed @codestyle
  directory  ~/.local/share/bitplane/projects/codestyle
  repo       12 MB freed
```

## Examples

### A plane still holds it

Exit `1`.

```
$ bp project rm @codestyle
```
```
error[project_in_use]: @codestyle has worktrees in 2 planes

  bp-a3f9c2e1  holds a worktree of @codestyle
  auth-work    holds a worktree of @codestyle

remedy: Destroy those planes, or run bp rm @codestyle in each, then try again.
```
