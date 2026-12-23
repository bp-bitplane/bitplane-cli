# `bp run`

:::implemented

Everything on this page works as described.

:::

```
bp run <project> <script>... [-p <plane>]
```

## Flags

| flag | default | what it does |
| --- | --- | --- |
| `-p`, `--plane <id>` | the plane containing the current directory | Which plane's worktree to run in. |

## Examples

### Running a script

Exit `0`.

```
$ bp run @api install
```
```
@api  install  ok  4.2s
```

### Several scripts, in the order you named them

Exit `0`.

```
$ bp run @api link-alfonz install
```
```
@api  link-alfonz  ok  0.0s
@api  install      ok  4.2s
```
