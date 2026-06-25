# Architecture

## Module Boundaries

`manifestctl` is split so core manifest logic stays independent from terminal rendering.

- `src/cli`: clap-based argument parsing and command dispatch.
- `src/app`: runtime application state used by the TUI.
- `src/manifest`: manifest model, parser, writer, and validation.
- `src/snippets`: snippet creation and include helpers.
- `src/diff`: unified diff generation.
- `src/fs`: backup-before-write filesystem helpers.
- `src/tui`: terminal lifecycle, event handling, and views.

## Why Core Logic Is Separate From TUI

The manifest parser, writer, and validator are easier to test and safer to evolve when they do not depend on `ratatui` or `crossterm`.

The TUI should translate user input into actions and render the current state. It should not own manifest parsing rules or filesystem safety policy.

## Safe Write Flow

The intended write path is:

1. Parse the current manifest or snippet into the in-memory model.
2. Validate the model.
3. Render the diff preview.
4. Create a backup of the existing file.
5. Write the new XML.

This keeps destructive operations explicit and makes it hard to overwrite a manifest silently.

## Manifest and Snippet Model

`manifestctl` treats snippets as first-class inputs, not a special case hidden behind `default.xml`.

The current model covers:

- remotes
- default config
- includes
- projects

Projects support the common repo manifest attributes used by local editing workflows:

- `name`
- `path`
- `remote`
- `revision`
- `groups`
- `clone-depth`

## Testing Expectations

- Parser, writer, validator, snippets, and filesystem helpers should be covered by tests.
- TUI behavior should stay thin enough that most logic can be verified without a live terminal.
- Keep tests focused on concrete behavior rather than deep mocking.

## Future Direction

The project should continue growing toward richer local manifest editing, better diff workflows, and more explicit safety checks.

This should not lock the codebase into a one-time "V1" mindset. The architecture should remain small, testable, and easy to extend as real workflows appear.
