# Member syntax

:::in-progress

Everything on this page works, except `bp project adopt`, which
one error message sends you to and which does not exist yet.

:::

## The branch suffix

### The one path a suffix cannot express

Exit `2`.

```
$ bp create ~/projects/weird:name -b feat-x
```
```
error[member_path_ambiguous]: ~/projects/weird:name could be a path or a member with a branch suffix

remedy: Register it with bp project adopt and use its @name instead.
```
