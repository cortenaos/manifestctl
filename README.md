# manifestctl

`manifestctl` is a TUI-first manager for Android `repo` manifests: lazygit for AOSP repo manifests.

The project is in early development and focuses on local manifest editing, validation, snippets, diff preview, and safe write workflows.

## What is manifestctl?

`manifestctl` helps Android platform maintainers inspect and edit `repo` manifest XML files without treating them as one-off text blobs. It understands common manifest concepts such as remotes, defaults, includes, projects, project paths, revisions, groups, and clone depth.

## Why this exists

Android manifest repos often spread projects across `default.xml` and local snippets. Manual edits are easy to get wrong: duplicate paths, unknown remotes, missing include files, and unsafe overwrites can break a sync or lose work.

`manifestctl` aims to make those edits visible and safer before anything is written.

## Features

- Parse common Android `repo` manifest elements.
- Treat snippets as first-class manifest files.
- Validate duplicate project names and paths.
- Validate missing include files, unknown remotes, and invalid clone depth.
- Render manifest XML from the parsed model.
- Generate unified diff previews.
- Create backups before writing files.
- Provide a basic keyboard-first TUI shell.

## Installation

There is no packaged release yet. Build from source:

```bash
cargo build --release
```

## Development setup

Install a current Rust toolchain, then clone the repository and run:

```bash
cargo test
```

This is a binary CLI/TUI app, so `Cargo.lock` is committed for reproducible builds.

## Running locally

```bash
cargo run -- --help
cargo run -- --root tests/fixtures tui
```

The TUI currently provides a shell for browsing manifest files and project details. Editing flows are intentionally minimal while the safe core is built out.

## Testing

Run the standard checks before submitting changes:

```bash
cargo fmt --check
cargo clippy --all-targets --all-features -- -D warnings
cargo test
cargo run -- --help
```

Parser, writer, validation, snippets, diff, and filesystem safety code should stay testable without launching the TUI.

## Project architecture

- `src/main.rs`: process entrypoint only.
- `src/cli`: argument parsing and command dispatch.
- `src/app`: application state shared by the TUI.
- `src/manifest`: manifest model, parser, writer, and validation.
- `src/snippets`: snippet creation and include helpers.
- `src/diff`: unified text diff generation.
- `src/fs`: safe filesystem operations such as backup-before-write.
- `src/tui.rs`: terminal setup, event loop, and current views.

Core manifest logic should not depend on `ratatui` or `crossterm`.

## Manifest safety model

- Never overwrite a manifest without creating a backup first.
- Show a diff before writing changed XML.
- Validate before write when possible.
- Do not assume all projects live in `default.xml`; snippets are part of the model.

## Roadmap

- Expand TUI editing flows.
- Improve snippet browsing and creation.
- Add better manifest selection and diff previews.
- Keep the core parser, writer, and validator small and testable.

## Contributing

- Keep changes small and reviewable.
- Prefer minimal, correct diffs over clever abstractions.
- Preserve safety checks and tests.

## License

```license
Copyright (C) 2026-present  The CortenaOS Project

This program is free software: you can redistribute it and/or modify
it under the terms of the GNU General Public License as published by
the Free Software Foundation, either version 3 of the License, or
(at your option) any later version.

This program is distributed in the hope that it will be useful,
but WITHOUT ANY WARRANTY; without even the implied warranty of
MERCHANTABILITY or FITNESS FOR A PARTICULAR PURPOSE.  See the
GNU General Public License for more details.
```
