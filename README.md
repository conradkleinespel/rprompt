# Rustastic Prompt

`rprompt` makes it easy to prompt for input in a console application on all platforms, Unix and Windows alike.

## Usage

Add `rprompt` as a dependency in Cargo.toml:

```toml
[dependencies]
rprompt = "2.3"
```

For testing or custom use-cases, you can use `ConfigBuilder` with
`read_reply_with_config` and `prompt_reply_with_config`:

```rust
use std::io::Cursor;
use rprompt::ConfigBuilder;

let mut input = Cursor::new("Foobar\n");
let mut output = Cursor::new(Vec::<u8>::new());
let config = ConfigBuilder::new()
    .input_reader(&mut input)
    .output_writer(&mut output)
    .build();
let name = rprompt::prompt_reply_with_config("What's your name? ", config).unwrap();
assert_eq!(name, "Foobar");
```

See examples and docs at [https://docs.rs/rprompt](https://docs.rs/rprompt).

See [UPGRADE.md](UPGRADE.md) for the upgrade guide when coming from an older version.

## License

The source code is released under the Apache 2.0 license.
