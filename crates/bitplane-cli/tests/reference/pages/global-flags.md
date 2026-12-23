# Global flags and directories

:::implemented

Everything on this page works as described.

:::

## Global flags

| flag | default | what it does |
| --- | --- | --- |
| `--planes-dir <path>` | a directory | Where plane directories live for this invocation. |
| `--projects-dir <path>` | a directory | Where project directories live for this invocation. |
| `--config <path>` | a file | The config file to read instead of the default. |
| `--json` | — | Render machine output instead of human output — the response on stdout, a failure on stderr. See `--json` below. |
| `-h`, `--help` | — | Print help for the command and exit `0`. |
| `--progress-fd <n>` | an open fd | Write progress events to fd `n` as JSON lines. `bp create` only. |
| `--stdin` | — | Read one request as JSON from stdin instead of a command. |
| `-V`, `--version` | — | Print `bp <version>` and exit `0`. With `--json`, print `{"version": …, "contract": …}` instead. |
