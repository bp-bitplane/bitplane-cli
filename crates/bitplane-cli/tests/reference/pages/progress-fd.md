# Progress on an fd

:::implemented

Everything on this page works as described.

:::

```
bp create <member>... --progress-fd <n>
```

Exit `0`.

```
$ bp create @api @web -b feat-login --json --progress-fd 3 3>progress.jsonl | jq .id
```
```
"bp-a3f9c2e1"
```

## Flags

| flag | default | what it does |
| --- | --- | --- |
| `--progress-fd <n>` | — | Write progress events to fd `n`, one JSON object per line. |
