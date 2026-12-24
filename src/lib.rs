//! This library makes it easy to prompt for input in a console application on all platforms, Unix
//! and Windows alike.
//!
//! Here's how you can prompt for a reply:
//! ```no_run
//! let name = rprompt::prompt_reply("What's your name? ").unwrap();
//! println!("Your name is {}", name);
//! ```
//!
//! Alternatively, you can read the reply without prompting:
//! ```no_run
//! let name = rprompt::read_reply().unwrap();
//! println!("Your name is {}", name);
//! ```
//!
//! If you need more control over the source of the input, which can be useful if you want to unit
//! test your CLI or handle pipes gracefully, you can use `read_reply_with_config` or
//! `prompt_reply_with_config` with any reader or writer you want:
//! ```
//! use std::io::Cursor;
//! use rprompt::ConfigBuilder;
//!
//! let mut input = Cursor::new("Foobar\n");
//! let mut output = Cursor::new(Vec::<u8>::new());
//! let config = ConfigBuilder::new()
//!     .input_reader(&mut input)
//!     .output_writer(&mut output)
//!     .build();
//! let name = rprompt::prompt_reply_with_config("What's your name? ", config).unwrap();
//! assert_eq!(name, "Foobar");
//! ```

use crate::config::{InputTarget, OutputTarget};
use rtoolbox::fix_line_issues::fix_line_issues;
use rtoolbox::print_tty::print_tty;
use std::fs::OpenOptions;
use std::io::{self, BufRead, Read, Write};

mod config;
pub use config::{Config, ConfigBuilder};

/// Reads user input from stdin
pub fn read_reply() -> std::io::Result<String> {
    read_reply_with_config(ConfigBuilder::new().build())
}

/// Reads user input using the given config
pub fn read_reply_with_config(mut config: Config<'_>) -> std::io::Result<String> {
    match &mut config.input {
        InputTarget::FilePath(path) => {
            let mut input = open_input(path.as_str())?;
            read_line_from_read(&mut *input)
        }
        InputTarget::Data(data) => read_line_from_read(data),
        InputTarget::Reader(reader) => read_line_from_read(&mut **reader),
    }
}

fn read_line_from_read(reader: &mut dyn Read) -> std::io::Result<String> {
    let mut bytes = Vec::new();
    let mut byte = [0u8; 1];
    loop {
        if reader.read(&mut byte)? == 0 {
            break;
        }
        bytes.push(byte[0]);
        if byte[0] == b'\n' {
            break;
        }
    }
    let line = String::from_utf8(bytes)
        .map_err(|error| io::Error::new(io::ErrorKind::InvalidData, error))?;
    fix_line_issues(line)
}

/// Reads user input from anything that implements BufRead
#[deprecated(
    since = "2.3.0",
    note = "Use `read_reply_with_config` with `ConfigBuilder::input_reader` instead."
)]
pub fn read_reply_from_bufread(reader: &mut impl BufRead) -> std::io::Result<String> {
    let config = ConfigBuilder::new()
        .input_reader(&mut *reader)
        .output_discard()
        .build();
    read_reply_with_config(config)
}

/// Displays a message on the TTY, then reads user input from stdin
pub fn prompt_reply(prompt: impl ToString) -> std::io::Result<String> {
    prompt_reply_with_config(prompt, ConfigBuilder::new().build())
}

/// Displays a message, then reads user input using the given config
pub fn prompt_reply_with_config(
    prompt: impl ToString,
    mut config: Config<'_>,
) -> std::io::Result<String> {
    write_prompt(&mut config.output, &prompt.to_string())?;
    read_reply_with_config(config)
}

fn write_prompt(output: &mut OutputTarget<'_>, prompt: &str) -> std::io::Result<()> {
    match output {
        OutputTarget::FilePath(path) => {
            if path.as_str() == config::DEFAULT_OUTPUT_PATH {
                print_tty(prompt)
            } else {
                let mut file = OpenOptions::new().write(true).open(path)?;
                file.write_all(prompt.as_bytes())?;
                file.flush()
            }
        }
        OutputTarget::Writer(writer) => {
            writer.write_all(prompt.as_bytes())?;
            writer.flush()
        }
        OutputTarget::Void => Ok(()),
    }
}

/// Displays a message on the TTY, then reads user input from anything that implements BufRead
#[deprecated(
    since = "2.3.0",
    note = "Use `prompt_reply_with_config` with `ConfigBuilder::input_reader` and `ConfigBuilder::output_writer` instead."
)]
pub fn prompt_reply_from_bufread(
    reader: &mut impl BufRead,
    writer: &mut impl Write,
    prompt: impl ToString,
) -> std::io::Result<String> {
    let config = ConfigBuilder::new()
        .input_reader(&mut *reader)
        .output_writer(&mut *writer)
        .build();
    prompt_reply_with_config(prompt, config)
}

#[cfg(unix)]
fn open_input(path: &str) -> std::io::Result<Box<dyn Read>> {
    Ok(Box::new(OpenOptions::new().read(true).open(path)?))
}

#[cfg(windows)]
fn open_input(path: &str) -> std::io::Result<Box<dyn Read>> {
    if path != config::DEFAULT_INPUT_PATH {
        return Ok(Box::new(OpenOptions::new().read(true).open(path)?));
    }

    use std::os::windows::io::FromRawHandle;
    use windows_sys::Win32::Foundation::{GENERIC_READ, GENERIC_WRITE, INVALID_HANDLE_VALUE};
    use windows_sys::Win32::Storage::FileSystem::{
        CreateFileA, FILE_SHARE_READ, FILE_SHARE_WRITE, OPEN_EXISTING,
    };
    use windows_sys::core::PCSTR;

    let handle = unsafe {
        CreateFileA(
            b"CONIN$\x00".as_ptr() as PCSTR,
            GENERIC_READ | GENERIC_WRITE,
            FILE_SHARE_READ | FILE_SHARE_WRITE,
            std::ptr::null(),
            OPEN_EXISTING,
            0,
            std::ptr::null_mut() as _,
        )
    };

    if handle == INVALID_HANDLE_VALUE {
        return Err(std::io::Error::last_os_error());
    }

    Ok(Box::new(unsafe {
        std::fs::File::from_raw_handle(handle as _)
    }))
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;
    use std::io::{self, Cursor};
    use std::path::{Path, PathBuf};
    use std::sync::atomic::{AtomicU64, Ordering};
    use std::time::{SystemTime, UNIX_EPOCH};

    static NEXT_TEMP_ID: AtomicU64 = AtomicU64::new(0);

    struct TempPath(PathBuf);

    impl TempPath {
        fn new(label: &str) -> Self {
            let id = NEXT_TEMP_ID.fetch_add(1, Ordering::Relaxed);
            let nanos = SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .unwrap()
                .as_nanos();
            let file_name = format!(
                "rprompt-test-{}-{}-{}-{}.tmp",
                std::process::id(),
                id,
                nanos,
                label
            );
            TempPath(std::env::temp_dir().join(file_name))
        }

        fn path(&self) -> &Path {
            &self.0
        }

        fn as_string(&self) -> String {
            self.0.to_string_lossy().into_owned()
        }
    }

    impl Drop for TempPath {
        fn drop(&mut self) {
            let _ = fs::remove_file(&self.0);
        }
    }

    #[test]
    fn read_reply_with_config_reads_input_data() {
        let config = ConfigBuilder::new().input_data("Foobar\n").build();
        assert_eq!(read_reply_with_config(config).unwrap(), "Foobar");
    }

    #[test]
    fn read_reply_with_config_strips_crlf() {
        let config = ConfigBuilder::new().input_data("Foobar\r\n").build();
        assert_eq!(read_reply_with_config(config).unwrap(), "Foobar");
    }

    #[test]
    fn read_reply_with_config_reads_reader_one_line_at_a_time() {
        let mut input = Cursor::new("Foobar\nAda\n");
        let config = ConfigBuilder::new().input_reader(&mut input).build();
        assert_eq!(read_reply_with_config(config).unwrap(), "Foobar");

        let config = ConfigBuilder::new().input_reader(&mut input).build();
        assert_eq!(read_reply_with_config(config).unwrap(), "Ada");
    }

    #[test]
    fn read_reply_with_config_reads_input_file() {
        let path = TempPath::new("input");
        fs::write(path.path(), "Foobar\r\n").unwrap();

        let config = ConfigBuilder::new()
            .input_file_path(path.as_string())
            .build();
        assert_eq!(read_reply_with_config(config).unwrap(), "Foobar");
    }

    #[test]
    fn read_reply_with_config_errors_on_missing_input_file() {
        let path = TempPath::new("missing-input");
        let config = ConfigBuilder::new()
            .input_file_path(path.as_string())
            .build();

        let error = read_reply_with_config(config).unwrap_err();
        assert_eq!(error.kind(), io::ErrorKind::NotFound);
    }

    #[test]
    fn read_reply_with_config_errors_on_eof_without_newline() {
        for data in ["", "Foobar"] {
            let config = ConfigBuilder::new().input_data(data).build();
            let error = read_reply_with_config(config).unwrap_err();
            assert_eq!(error.kind(), io::ErrorKind::UnexpectedEof);
        }
    }

    #[test]
    fn read_reply_with_config_errors_on_invalid_utf8() {
        let config = ConfigBuilder::new()
            .input_data(vec![b'C', 0xff, b'\n'])
            .build();

        let error = read_reply_with_config(config).unwrap_err();
        assert_eq!(error.kind(), io::ErrorKind::InvalidData);
    }

    #[test]
    fn prompt_reply_with_config_writes_prompt_to_writer() {
        let mut input = Cursor::new("Foobar\n");
        let mut output = Cursor::new(Vec::<u8>::new());
        let config = ConfigBuilder::new()
            .input_reader(&mut input)
            .output_writer(&mut output)
            .build();

        let reply = prompt_reply_with_config("What's your name? ", config).unwrap();
        assert_eq!(reply, "Foobar");
        assert_eq!(
            String::from_utf8(output.into_inner()).unwrap(),
            "What's your name? "
        );
    }

    #[test]
    fn prompt_reply_with_config_discards_output() {
        let config = ConfigBuilder::new()
            .input_data("Foobar\n")
            .output_discard()
            .build();

        let reply = prompt_reply_with_config("What's your name? ", config).unwrap();
        assert_eq!(reply, "Foobar");
    }

    #[test]
    fn prompt_reply_with_config_writes_prompt_to_output_file() {
        let path = TempPath::new("output");
        fs::write(path.path(), "").unwrap();

        let config = ConfigBuilder::new()
            .input_data("Foobar\n")
            .output_file_path(path.as_string())
            .build();

        let reply = prompt_reply_with_config("What's your name? ", config).unwrap();
        assert_eq!(reply, "Foobar");
        assert_eq!(
            fs::read_to_string(path.path()).unwrap(),
            "What's your name? "
        );
    }

    #[test]
    fn prompt_reply_with_config_errors_on_missing_output_file() {
        let path = TempPath::new("missing-output");
        let config = ConfigBuilder::new()
            .input_data("Foobar\n")
            .output_file_path(path.as_string())
            .build();

        let error = prompt_reply_with_config("What's your name? ", config).unwrap_err();
        assert_eq!(error.kind(), io::ErrorKind::NotFound);
    }

    #[test]
    #[allow(deprecated)]
    fn deprecated_read_reply_from_bufread_still_works() {
        let mut input = Cursor::new("Foobar\r\n");

        assert_eq!(read_reply_from_bufread(&mut input).unwrap(), "Foobar");
    }

    #[test]
    #[allow(deprecated)]
    fn deprecated_prompt_reply_from_bufread_still_works() {
        let mut input = Cursor::new("Foobar\n");
        let mut output = Cursor::new(Vec::<u8>::new());

        let reply =
            prompt_reply_from_bufread(&mut input, &mut output, "What's your name? ").unwrap();
        assert_eq!(reply, "Foobar");
        assert_eq!(
            String::from_utf8(output.into_inner()).unwrap(),
            "What's your name? "
        );
    }

    #[test]
    fn input_builder_last_setter_wins() {
        let config = ConfigBuilder::new()
            .input_data("first\n")
            .input_data("second\n")
            .build();
        assert_eq!(read_reply_with_config(config).unwrap(), "second");

        let mut input = Cursor::new("from reader\n");
        let config = ConfigBuilder::new()
            .input_data("from data\n")
            .input_reader(&mut input)
            .build();
        assert_eq!(read_reply_with_config(config).unwrap(), "from reader");

        let mut input = Cursor::new("from reader\n");
        let config = ConfigBuilder::new()
            .input_reader(&mut input)
            .input_data("from data\n")
            .build();
        assert_eq!(read_reply_with_config(config).unwrap(), "from data");

        let path = TempPath::new("precedence-input");
        fs::write(path.path(), "from file\n").unwrap();

        let config = ConfigBuilder::new()
            .input_data("from data\n")
            .input_file_path(path.as_string())
            .build();
        assert_eq!(read_reply_with_config(config).unwrap(), "from file");

        let config = ConfigBuilder::new()
            .input_file_path(path.as_string())
            .input_data("from data\n")
            .build();
        assert_eq!(read_reply_with_config(config).unwrap(), "from data");

        let mut input = Cursor::new("from reader\n");
        let config = ConfigBuilder::new()
            .input_file_path(path.as_string())
            .input_reader(&mut input)
            .build();
        assert_eq!(read_reply_with_config(config).unwrap(), "from reader");

        let mut input = Cursor::new("from reader\n");
        let config = ConfigBuilder::new()
            .input_reader(&mut input)
            .input_file_path(path.as_string())
            .build();
        assert_eq!(read_reply_with_config(config).unwrap(), "from file");
    }

    #[test]
    fn output_builder_last_setter_wins() {
        let mut first = Cursor::new(Vec::<u8>::new());
        let mut second = Cursor::new(Vec::<u8>::new());
        let config = ConfigBuilder::new()
            .input_data("Foobar\n")
            .output_writer(&mut first)
            .output_writer(&mut second)
            .build();
        assert_eq!(
            prompt_reply_with_config("Prompt: ", config).unwrap(),
            "Foobar"
        );
        assert!(first.into_inner().is_empty());
        assert_eq!(String::from_utf8(second.into_inner()).unwrap(), "Prompt: ");

        let mut output = Cursor::new(Vec::<u8>::new());
        let config = ConfigBuilder::new()
            .input_data("Foobar\n")
            .output_writer(&mut output)
            .output_discard()
            .build();
        assert_eq!(
            prompt_reply_with_config("Prompt: ", config).unwrap(),
            "Foobar"
        );
        assert!(output.into_inner().is_empty());

        let mut output = Cursor::new(Vec::<u8>::new());
        let config = ConfigBuilder::new()
            .input_data("Foobar\n")
            .output_discard()
            .output_writer(&mut output)
            .build();
        assert_eq!(
            prompt_reply_with_config("Prompt: ", config).unwrap(),
            "Foobar"
        );
        assert_eq!(String::from_utf8(output.into_inner()).unwrap(), "Prompt: ");

        let path = TempPath::new("precedence-output");
        fs::write(path.path(), "").unwrap();

        let mut output = Cursor::new(Vec::<u8>::new());
        let config = ConfigBuilder::new()
            .input_data("Foobar\n")
            .output_writer(&mut output)
            .output_file_path(path.as_string())
            .build();
        assert_eq!(
            prompt_reply_with_config("Prompt: ", config).unwrap(),
            "Foobar"
        );
        assert!(output.into_inner().is_empty());
        assert_eq!(fs::read_to_string(path.path()).unwrap(), "Prompt: ");

        fs::write(path.path(), "").unwrap();
        let mut output = Cursor::new(Vec::<u8>::new());
        let config = ConfigBuilder::new()
            .input_data("Foobar\n")
            .output_file_path(path.as_string())
            .output_writer(&mut output)
            .build();
        assert_eq!(
            prompt_reply_with_config("Prompt: ", config).unwrap(),
            "Foobar"
        );
        assert_eq!(String::from_utf8(output.into_inner()).unwrap(), "Prompt: ");
        assert_eq!(fs::read_to_string(path.path()).unwrap(), "");
    }
}
