# `bp project list`

:::implemented

Everything on this page works as described.

:::

```
bp project list
```

## Output

Exit `0`.

```
$ bp project list
```
```
  @api        owned    git@gitlab.com:acme/api.git
  @bitplane   adopted  /Users/alfonz/projects/bitplane
  @codestyle  owned    git@gitlab.com:acme/codestyle.git
```

## Examples

### A project file will not parse

Exit `3`.

```
$ bp project list
```
```
  @api        owned    git@gitlab.com:acme/api.git
  @bitplane   adopted  /Users/alfonz/projects/bitplane
  @codestyle  ~/.local/share/bitplane/projects/codestyle/project.toml: unknown key "default_branch"
```
