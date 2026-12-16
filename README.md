# Worktree Explorer

Worktree Explorer is a terminal interface for viewing and managing the Git
worktrees and local branches attached to a repository.

It shows each worktree's current commit, the age of that commit, branch, and
location. From the list you can inspect commit history, review local changes,
or remove a worktree. Repositories and their worktrees are displayed as a
tree.

Press **c** in the worktree list to calculate each checkout's size. The size
column shows `--` until then, and the repository row shows the sum of its
worktrees. The scan includes file contents under each checkout, including
untracked files and Git metadata, without following symbolic links.
Worktrees with no HEAD or an unavailable checkout keep `--` in the size column.
Pressing **c** again recalculates every scanned worktree. Press **r** with a
worktree selected to refresh the list and recalculate only that worktree's size.

## Build

You need a current Rust toolchain.

```shell
cargo build --release
```

The executable will be written to **target/release/worktree-explorer**.

## Run

Run it from anywhere inside a Git repository:

```shell
cargo run --release
```

You can also point it at a repository or any directory inside one:

```shell
cargo run --release -- ../my-repository
```

If you have installed or copied the executable somewhere on your PATH, use:

```shell
worktree-explorer [DIRECTORY]
```

**DIRECTORY** defaults to the current directory.

To scan **DIRECTORY** and its immediate child directories for repositories,
use:

```shell
worktree-explorer --recursive [DIRECTORY]
```

The recursive scan is limited to one level. Repositories discovered through
more than one checkout are shown only once.

To manage local branches instead of worktrees, use:

```shell
worktree-explorer --branches [DIRECTORY]
```

Branch mode can also be combined with `--recursive`.

## Controls

| Key | Action |
| --- | --- |
| ↑ / ↓ or j / k | Move or scroll |
| Page Up / Page Down | Move or scroll one page |
| Home / End | Select the first or last list row |
| h (recursive mode) | Hide or show repositories without linked worktrees |
| l | Show the selected worktree or branch's latest commits |
| i | Show worktree or branch information |
| s (worktree mode) | Cycle name, largest first, and smallest first sorting |
| d | Delete the selected linked worktree or local branch |
| c (worktree mode) | Calculate worktree sizes |
| r | Refresh the list and recalculate the selected worktree's size |
| Esc or q | Return to the worktree list |
| q from the worktree list | Quit |
| Ctrl-C | Quit immediately |

Name sorting orders repository paths, then branch names. Size sorting orders
repositories by their total and worktrees by their individual sizes. Unknown
sizes sort last; choosing a size sort starts the size scan if needed.
The primary checkout always appears first within its repository, regardless of
branch name or sort mode.

## Deleting worktrees

Deletion always requires confirmation.

If a worktree contains local changes or is locked, Worktree Explorer displays
the affected paths and requires a second force confirmation with uppercase
**D**. Large change lists can be reviewed with the normal scroll keys.

The main worktree cannot be deleted. Worktree Explorer also refuses to delete
the worktree containing its current working directory. Removing a worktree
does not delete its Git branch.

## Branch mode

Branch mode lists local branches with their latest commit and any worktree
where they are checked out. `l` shows branch history. `i` shows the configured
upstream and ahead/behind counts; checked-out branches also show nonzero
working-tree change counts. `d` deletes a local branch after confirmation.
Checked-out branches cannot be deleted, and unmerged branches require the
uppercase **D** force confirmation. Remote-tracking branches are never
modified.
