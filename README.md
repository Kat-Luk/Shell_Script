# rust-shell

A small custom shell written in Rust, imitating common Linux commands. Built as a course project for a Rust programming course.

The shell runs as a loop in the terminal: it prints a `$ ` prompt, reads a line, splits it into words and matches the words against known commands using slice patterns. Unknown input prints an error message and the loop continues.

## Commands

| Command | Description |
|---|---|
| `ls` | List files in the current directory (sorted, dotfiles hidden) |
| `ls -l` | List files with permissions, size in bytes, last modified time |
| `cd ..` | Move one directory up |
| `cd <folder>` | Move to a specific directory |
| `pwd` | Print the current working directory |
| `write <name>` | Append lines typed by the user to a file (created if missing); `q` on its own line stops |
| `cat <name>` | Print the contents of a file |
| `rm <name>` | Remove a file |
| `rmdir <name>` | Remove an empty directory |
| `rm -r <name>` | Remove a directory and everything inside it |
| `mkdir <name>` | Create a directory |
| `mkdir -p <path>` | Create a directory including missing parents |
| `help` | List all commands |

## Example session

```
$ mkdir demo          # create a directory
$ cd demo             # enter it
$ write notes.txt     # shows current content, then appends typed lines until "q"
$ cat notes.txt       # print the file
$ cd ..
$ ls -l               # d/- + rwx, size, modified time, name
$ rmdir demo          # fails with an error: demo is not empty
$ rm -r demo          # removes demo and its contents
```

Errors from user input (missing files, non-empty directories, wrong paths) are printed and the shell keeps running: commands that operate on user-provided paths return `io::Result`, errors propagate with the `?` operator to the dispatch loop in `main`, which reports them with `eprintln!`.

## Building and running

Requires a Rust toolchain (rustup).

```
cargo run
```

The only external dependency is [chrono](https://crates.io/crates/chrono), used to format file modification times in `ls -l` (the standard library has no date formatting).

## Project structure

```
src/
  main.rs                          input loop and command dispatch (match on slice patterns)
  shell_module/
    mod.rs                         module declarations
    commands.rs                    one function per command
    permission_helper.rs           readability/executability checks and time formatting for ls -l
```

## Design notes: Linux commands on Windows

The shell was developed on Windows while imitating Linux commands, and `ls -l` displays concepts Windows doesn't have. The chosen adaptations:

- **One `rwx` triple instead of owner/group/other.** The Rust standard library exposes no separate owner/group/other permissions on Windows, so the permission string shows a single triple.
- **Executability by extension.** Windows has no execute permission bit; whether a file is executable is decided by its extension (`exe`, `bat`, `cmd`, `com`) — the core of the list Windows itself keeps in the `PATHEXT` environment variable.
- **Directories always get `x`.** On Linux, `x` on a directory means it can be entered. On a default Windows system directory traversal is effectively always permitted, and the standard library offers no way to query it, so directories are always shown as enterable.
- **Readability is probed with a real operation.** `File::open` for files, `fs::read_dir` for directories — opening a directory like a file fails on Windows even when the directory is perfectly readable, so the two cases need different probes.
