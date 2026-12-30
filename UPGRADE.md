# Upgrade Policy for `rprompt`

## Overview

This policy outlines the versioning and upgrade path for `rprompt`.

Please report any upgrading issues or feedback to the project's issue tracker.

## rprompt 2.2 => 2.3: additive `ConfigBuilder` API

`rprompt` 2.3 adds `ConfigBuilder` and the `read_reply_with_config` /
`prompt_reply_with_config` functions so callers can configure input, output,
files, readers, writers, and discarded output. This is an additive minor
release: existing 2.2 code continues to compile, and the 2.x
`read_reply_from_bufread` / `prompt_reply_from_bufread` functions remain
available as deprecated compatibility shims that emit warnings.

### API mapping

| 2.2 API                                                       | 2.3 addition / note                                                                                                                   |
| ------------------------------------------------------------- | ------------------------------------------------------------------------------------------------------------------------------------- |
| `read_reply_from_bufread(&mut reader)`                        | deprecated; use `read_reply_with_config(ConfigBuilder::new().input_reader(&mut reader).output_discard().build())`                     |
| `prompt_reply_from_bufread(&mut reader, &mut writer, prompt)` | deprecated; use `prompt_reply_with_config(prompt, ConfigBuilder::new().input_reader(&mut reader).output_writer(&mut writer).build())` |
| `read_reply()`                                                | unchanged; or configure `read_reply_with_config`                                                                                      |
| `prompt_reply(prompt)`                                        | unchanged; or configure `prompt_reply_with_config`                                                                                    |

### Before and after

Existing 2.2 calls continue to work in 2.3 (with deprecation warnings):

```rust
use std::io::Cursor;
use rprompt::{prompt_reply_from_bufread, read_reply_from_bufread};

let mut input = Cursor::new("Foobar\n");
let reply = read_reply_from_bufread(&mut input).unwrap();

let mut input = Cursor::new("Foobar\r\n");
let mut output = Cursor::new(Vec::<u8>::new());
let reply = prompt_reply_from_bufread(&mut input, &mut output, "What's your name? ").unwrap();
```

New 2.3 code can use `ConfigBuilder` with borrowed readers and writers:

```rust
use std::io::Cursor;
use rprompt::{ConfigBuilder, prompt_reply_with_config, read_reply_with_config};

let mut input = Cursor::new("Foobar\n");
let config = ConfigBuilder::new()
    .input_reader(&mut input)
    .output_discard()
    .build();
let reply = read_reply_with_config(config).unwrap();

let mut input = Cursor::new("Foobar\r\n");
let mut output = Cursor::new(Vec::<u8>::new());
let config = ConfigBuilder::new()
    .input_reader(&mut input)
    .output_writer(&mut output)
    .build();
let reply = prompt_reply_with_config("What's your name? ", config).unwrap();
```

See `examples/migrate_220_to_230.rs` for a runnable 2.2-to-2.3 example.

## Versioning Rules

### Patch Versions (`x.y.Z`)

- **Definition**: Bug fixes, performance improvements, and minor documentation
  updates.
- **Compatibility**: Fully backward-compatible. No breaking changes.
- **User Action**: Safe to upgrade without code modifications.

### Minor Versions (`x.Y.z`)

- **Definition**: New features, enhancements, and deprecations.
- **Compatibility**: Backward-compatible. Deprecated APIs remain functional but
  emit warnings.
- **User Action**:
  1. Upgrade to the latest minor version.
  2. Address deprecation warnings to prepare for the next major version.

### Major Versions (`X.y.z`)

- **Definition**: Breaking changes, API redesigns, or significant architectural
  shifts.
- **Compatibility**: Not backward-compatible. Deprecated APIs may be removed.
- **User Action**:
  1. Upgrade to the latest minor version of the current major release.
  2. Fix all deprecation warnings.
  3. Upgrade to the next major version.
