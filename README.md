# keep-tidy

A macOS file automation app inspired by [Hazel](https://www.noodlesoft.com/). Watch folders and apply rules to automatically organise files as they arrive.

> [!important]
> This app was vibe coded with claude code.
>
> It is in early alpha stage at best
>
> Use it at your own risk!

![image](docs/screenshot-01.png)

## Features

- Watch any number of folders for new and changed files
- Rules with one or more conditions combined with **All** or **Any** logic
- Chain multiple actions per rule, executed in order
- Manually trigger a rule against all existing files in a folder
- Persistent config at `~/.config/keep-tidy/config.toml`
- Activity log showing every action taken and its outcome

### Conditions

| Condition     | Description                                                               |
| ------------- | ------------------------------------------------------------------------- |
| Name (glob)   | Match filename stem against a shell glob, e.g. `IMG_*`                    |
| Name (regex)  | Match filename stem against a regular expression                          |
| Extension     | Case-insensitive extension match, e.g. `pdf`                              |
| Kind          | File, Folder, or Any                                                      |
| Size          | Compare file size with `<`, `>`, or `=` in Bytes / KB / MB / GB           |
| Date Modified | Compare modification date relative to N days ago or an absolute timestamp |
| Date Created  | Compare creation date relative to N days ago or an absolute timestamp     |

Every condition has a **NOT** toggle. When active, the condition is inverted — the rule only matches items that do _not_ satisfy it. This is useful for excluding specific files or folders, for example ignoring a destination subfolder that your own rules create:

- Kind = Folder
- Name (glob) **NOT** matching `2026`
- → Move to Archive/

### Actions

| Action              | Description                                                                                                |
| ------------------- | ---------------------------------------------------------------------------------------------------------- |
| Move to Folder      | Move the file to a fixed destination folder                                                                |
| Copy to Folder      | Copy the file to a fixed destination folder                                                                |
| Rename              | Rename in place using a pattern; tokens: `{name}` `{ext}` `{date}` `{datetime}` `{year}` `{month}` `{day}` |
| Move to Trash       | Send the file to the macOS Trash                                                                           |
| Run Script          | Run a shell command; `%f` is substituted with the file path                                                |
| Sort into Subfolder | Create and move into a subfolder by date pattern (e.g. `%Y/%m`), name prefix, or extension                 |
| Notify              | Show a macOS notification; `%f` is substituted with the filename                                           |

## Building

Requires Rust 1.75+ and macOS.

```sh
cargo build --release
```

The binary is at `target/release/keep-tidy`.

## Running

```sh
cargo run
```

Or after a release build:

```sh
./target/release/keep-tidy
```

## Debug Logging

Set `RUST_LOG` before launching to enable log output on the terminal.

Show all debug messages:

```sh
RUST_LOG=debug cargo run
```

Show only rule-matching decisions (why each file did or did not match a rule):

```sh
RUST_LOG=keep_tidy_core=debug cargo run
```

Example output:

```
[DEBUG keep_tidy_core::engine] [rule 'Archive PDFs'] [0] extension 'pdf': file ext='pdf' → true
[DEBUG keep_tidy_core::engine] [rule 'Archive PDFs'] [1] date modified GreaterThan 30 days ago (2026-04-29): file modified=2025-11-03 14:22 → true
[DEBUG keep_tidy_core::engine] [rule 'Archive PDFs'] 'invoice.pdf': ALL of 2 condition(s) → matched

[DEBUG keep_tidy_core::engine] [rule 'Archive PDFs'] [0] extension 'pdf': file ext='txt' → false
[DEBUG keep_tidy_core::engine] [rule 'Archive PDFs'] 'notes.txt': ALL of 2 condition(s) → no match
```

## Crate Structure

```
crates/
  keep-tidy-core/   pure library — rule engine, condition evaluation,
                    action execution, file watching, config I/O
  keep-tidy-app/    iced GUI — views, messages, subscriptions
```

`keep-tidy-core` has no GUI dependency and can be used or tested independently.

## Config File

Rules and watched folders are stored in `~/.config/keep-tidy/config.toml` and reloaded automatically on each launch. The file is written on every change so settings survive restarts.
