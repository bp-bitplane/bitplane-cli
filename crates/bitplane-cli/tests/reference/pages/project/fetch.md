# `bp project fetch`

:::implemented

Everything on this page works as described.

:::

```
bp project fetch [<project>...]
```

## Output

Exit `0`.

```
$ bp project fetch
```
```
  @api        fetched   3 refs updated
  @bitplane   -         nothing to fetch (adopted)
  @codestyle  fetched   up to date
```

## Examples

### One project

Exit `0`.

```
$ bp project fetch @api
```
```
  @api  fetched  3 refs updated
```

### The forge is unreachable

Exit `1`.

```
$ bp project fetch
```
```
  @api        failed   git fetch --quiet exited 128: ssh: connect to host gitlab.com port 22: Connection refused
  @bitplane   -        nothing to fetch (adopted)
  @codestyle  fetched  up to date
```

```
error[fetch_failed]: 1 of 2 fetchable projects could not be fetched

  @api  git fetch --quiet exited 128: ssh: connect to host gitlab.com port 22: Connection refused
```
