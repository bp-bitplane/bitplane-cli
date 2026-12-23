# `bp rename`

:::not-implemented

`bp rename` does not exist yet. This page is the specification it is being built
against, not a description of the binary.

:::

```
bp rename <new-id> [-p <plane>]
```

## Flags

| flag | default | what it does |
| --- | --- | --- |
| `-p`, `--plane <id>` | the plane containing the current directory | Which plane to rename. |

## Output

Exit `0`.

```
$ bp rename auth-work
```
```
auth-work  ~/planes/auth-work

  @api  feat-login  renamed  acme/api
  @web  feat-login  renamed  acme/web

bp-a3f9c2e1 is now auth-work
```
