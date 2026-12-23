# Refusals and waivers

:::in-progress

Nothing raises `project_in_use` or `repair_failed` yet: they belong
to commands that do not exist. Some remedies name such commands too: `bp doctor`,
`bp project adopt` and `bp project show`.

:::

## Refusals

### What a refusal prints

Exit `1`.

```
$ bp destroy
```
```
error[refused]: refusing to destroy bp-a3f9c2e1: 2 of 3 members have work that would be lost

  @api  feat-login has uncommitted changes
  @api  feat-login has commits that are not on origin
  @web  feat-login has untracked files

remedy: Inspect the members listed. Re-run with --waive uncommitted --waive untracked --waive unpushed to accept losing that work.
```
