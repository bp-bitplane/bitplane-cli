# Requests on stdin

:::implemented

Everything on this page works as described.

:::

```
bp --stdin [--json] [--progress-fd <n>] < request.json
```

Exit `0`.

```
$ echo '{"action":"plane_list","health":"cheap"}' | bp --stdin --json
```
```
{"action":"plane_list","planes":[]}
```

## What comes back

| flag | default | what it does |
| --- | --- | --- |
| `--stdin` with a subcommand | `2` | `bad_usage` |

## The contract version

Exit `0`.

```
$ bp --version --json
```
```
{"version":"0.1.0","contract":1}
```
