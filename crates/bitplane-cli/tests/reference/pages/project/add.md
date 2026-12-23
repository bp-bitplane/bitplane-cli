# `bp project add`

:::implemented

Everything on this page works as described.

:::

```
bp project add <url> [--name <name>]
```

## Flags

| flag | default | what it does |
| --- | --- | --- |
| `--name <name>` | the URL's path, after the host | The project's name, which is also its directory name. |

## Output

Exit `0`.

```
$ bp project add git@gitlab.com:acme/codestyle.git
```
```
@acme/codestyle  owned
  source     git@gitlab.com:acme/codestyle.git
  directory  ~/.local/share/bitplane/projects/acme/codestyle
  default    main
```

## Examples

### A nested group becomes a nested name

Exit `0`.

```
$ bp project add git@gitlab.com:acme/platform/tooling/codestyle.git
```
```
@acme/platform/tooling/codestyle  owned
  source     git@gitlab.com:acme/platform/tooling/codestyle.git
  directory  ~/.local/share/bitplane/projects/acme/platform/tooling/codestyle
  default    main
```

### The repo is already registered

Exit `2`.

```
$ bp project add git@gitlab.com:acme/codestyle.git
```
```
error[project_name_taken]: acme/codestyle is already registered from that url
```

### The name is taken by a different repo

Exit `2`.

```
$ bp project add git@github.com:acme/codestyle.git
```
```
error[project_name_taken]: acme/codestyle is already a project

remedy: acme/codestyle-2 is free; re-run with --name acme/codestyle-2.
```

### The name would nest inside another project

Exit `2`.

```
$ bp project add git@gitlab.com:acme/codestyle.git
```
```
error[project_name_nests]: acme/codestyle would sit inside the project acme

remedy: Choose a name outside acme, or rename acme first.
```

### The URL derives a name the charset will not take

Exit `2`.

```
$ bp project add git@gitlab.com:acme/code+style.git
```
```
error[derived_name_invalid]: code+style is not a name bitplane can derive a project from

remedy: Re-run with --name <name>, using lowercase letters, digits and . _ - in each / -separated segment.
```
