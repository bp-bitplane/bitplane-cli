# Bitplane plane

This directory is a bitplane plane: a set of git worktrees, one per member repository, managed by the `bp` CLI.
The plane root itself is not a git repository, so run git commands inside a member.

- `bp --help` lists the commands. `bp show` lists this plane's members and their paths, and `bp status` shows each member's branch and dirty state.
- Each member is its own repository with its own branch. Before working in one, read its `AGENTS.md` (or `CLAUDE.md`, if that's all it has).
- Don't edit `plane.toml` or `.bitplane/` by hand. Change members with `bp add` and `bp rm`.
