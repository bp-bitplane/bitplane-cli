# `bp project adopt`

:::not-implemented

`bp project adopt` does not exist yet. This page is the specification it is being built
against, not a description of the binary.

:::

```
bp project adopt <path> [--name <name>]
```

## Flags

| flag | default | what it does |
| --- | --- | --- |
| `--name <name>` | the last segment of the path | The project's name, which is also its directory name. |

## Output

Exit `0`.

```
$ bp project adopt ~/projects/bitplane
```
```
@bitplane  adopted
  source     /Users/alfonz/projects/bitplane
  directory  ~/.local/share/bitplane/projects/bitplane
  default    main
```
