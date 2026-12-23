# Coddyy

Coddyy is a free, local CLI coding assistant written in Rust.

## Status

Coddyy currently provides exact single-occurrence file edits, local command execution without a shell, and a Cargo test shortcut. Natural-language planning and LLM integrations are not implemented.

## Requirements

- A recent stable Rust toolchain
- No third-party crates

## Build

```bash
cargo build
```

## Usage

```bash
cargo run -- edit path/to/file.txt --find "old text" --replace "new text"
cargo run -- run -- rustc --version
cargo run -- test
```

The `edit` command refuses to write unless `--find` occurs exactly once in the file. The `run` command executes the given executable directly and does not use a shell.

## Run tests

```bash
cargo test
```
