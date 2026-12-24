use std::io::{Cursor, Read, Write};

#[cfg(unix)]
pub(crate) const DEFAULT_INPUT_PATH: &str = "/dev/tty";
#[cfg(unix)]
pub(crate) const DEFAULT_OUTPUT_PATH: &str = "/dev/tty";

#[cfg(windows)]
pub(crate) const DEFAULT_INPUT_PATH: &str = "CONIN$";
#[cfg(windows)]
pub(crate) const DEFAULT_OUTPUT_PATH: &str = "CONOUT$";

/// Specifies the source for input.
pub(crate) enum InputTarget<'a> {
    FilePath(String),
    Data(Cursor<Vec<u8>>),
    Reader(&'a mut dyn Read),
}

/// Specifies the destination for output.
pub(crate) enum OutputTarget<'a> {
    FilePath(String),
    Writer(&'a mut dyn Write),
    Void,
}

/// Configuration for prompting and reading a reply.
///
/// Obtained from `ConfigBuilder::build()`.
pub struct Config<'a> {
    pub(crate) input: InputTarget<'a>,
    pub(crate) output: OutputTarget<'a>,
}

/// A builder for creating a [`Config`].
///
/// This struct provides a convenient way to configure the behavior of reply reading,
/// such as specifying an input path, discarding output, etc.
///
/// # Examples
///
/// ## Setting custom input file path
/// ```
/// use rprompt::ConfigBuilder;
///
/// let config = ConfigBuilder::new()
///     .input_file_path("path/to/file/containing/reply")
///     .build();
/// ```
///
/// ## Reading from in-memory data
/// ```
/// use rprompt::ConfigBuilder;
///
/// let config = ConfigBuilder::new()
///     .input_data("my-reply\n")
///     .build();
/// ```
///
/// ## Reading from `impl Read`
/// ```
/// use std::io::Cursor;
/// use rprompt::ConfigBuilder;
///
/// let mut input = Cursor::new("my-reply\n");
/// let config = ConfigBuilder::new()
///     .input_reader(&mut input)
///     .build();
/// ```
///
/// ## Setting custom output file path
/// ```
/// use rprompt::ConfigBuilder;
///
/// let config = ConfigBuilder::new()
///     .output_file_path("path/to/file/for/prompt/output")
///     .build();
/// ```
///
/// ## Writing to `impl Write`
/// ```
/// use std::io::Cursor;
/// use rprompt::ConfigBuilder;
///
/// let mut output = Cursor::new(Vec::<u8>::new());
/// let config = ConfigBuilder::new()
///     .output_writer(&mut output)
///     .build();
/// ```
///
/// ## Discarding output
/// ```
/// use rprompt::ConfigBuilder;
///
/// let config = ConfigBuilder::new()
///     .output_discard()
///     .build();
/// ```
pub struct ConfigBuilder<'a> {
    input: InputTarget<'a>,
    output: OutputTarget<'a>,
}

impl<'a> Default for ConfigBuilder<'a> {
    fn default() -> Self {
        ConfigBuilder {
            input: InputTarget::FilePath(DEFAULT_INPUT_PATH.to_string()),
            output: OutputTarget::FilePath(DEFAULT_OUTPUT_PATH.to_string()),
        }
    }
}

impl<'a> ConfigBuilder<'a> {
    pub fn new() -> ConfigBuilder<'a> {
        ConfigBuilder::default()
    }

    /// Reads the reply from the file at the given path.
    pub fn input_file_path(self, file_path: impl Into<String>) -> ConfigBuilder<'a> {
        ConfigBuilder {
            input: InputTarget::FilePath(file_path.into()),
            ..self
        }
    }

    /// Reads the reply from the data.
    pub fn input_data(self, data: impl Into<Vec<u8>>) -> ConfigBuilder<'a> {
        ConfigBuilder {
            input: InputTarget::Data(Cursor::new(data.into())),
            ..self
        }
    }

    /// Reads the reply from a custom Read implementation.
    pub fn input_reader(self, reader: &'a mut dyn Read) -> ConfigBuilder<'a> {
        ConfigBuilder {
            input: InputTarget::Reader(reader),
            ..self
        }
    }

    /// Sends the output to the file at the given path.
    pub fn output_file_path(self, file_path: impl Into<String>) -> ConfigBuilder<'a> {
        ConfigBuilder {
            output: OutputTarget::FilePath(file_path.into()),
            ..self
        }
    }

    /// Sends output to a custom Write implementation.
    pub fn output_writer(self, writer: &'a mut dyn Write) -> ConfigBuilder<'a> {
        ConfigBuilder {
            output: OutputTarget::Writer(writer),
            ..self
        }
    }

    /// Discards any output.
    pub fn output_discard(self) -> ConfigBuilder<'a> {
        ConfigBuilder {
            output: OutputTarget::Void,
            ..self
        }
    }

    /// Builds the final [`Config`].
    pub fn build(self) -> Config<'a> {
        Config {
            input: self.input,
            output: self.output,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{prompt_reply_with_config, read_reply_with_config};
    use std::fs;

    #[test]
    fn reads_reply_from_input_file_path() {
        let dir = tempfile::tempdir().unwrap();
        let input_path = dir.path().join("input");
        fs::write(&input_path, "Foobar\n").unwrap();
        let input_path_string = input_path.to_string_lossy().into_owned();

        let config = ConfigBuilder::new()
            .input_file_path(input_path_string.clone())
            .build();

        let InputTarget::FilePath(path) = &config.input else {
            panic!("expected InputTarget::FilePath");
        };
        assert_eq!(path, &input_path_string);
        assert_eq!(read_reply_with_config(config).unwrap(), "Foobar");
    }

    #[test]
    fn reads_reply_from_input_data() {
        let config = ConfigBuilder::new().input_data("Foobar\n").build();

        let InputTarget::Data(data) = &config.input else {
            panic!("expected InputTarget::Data");
        };
        assert_eq!(data.get_ref().as_slice(), b"Foobar\n");
        assert_eq!(read_reply_with_config(config).unwrap(), "Foobar");
    }

    #[test]
    fn reads_reply_from_input_reader() {
        let mut input = Cursor::new("Foobar\n");
        let config = ConfigBuilder::new().input_reader(&mut input).build();

        assert!(matches!(&config.input, InputTarget::Reader(_)));
        assert_eq!(read_reply_with_config(config).unwrap(), "Foobar");
    }

    #[test]
    fn writes_prompt_to_output_file_path() {
        let dir = tempfile::tempdir().unwrap();
        let output_path = dir.path().join("output");
        // Production opens the output file write-only without create, so pre-create it.
        fs::write(&output_path, "").unwrap();
        let output_path_string = output_path.to_string_lossy().into_owned();

        let config = ConfigBuilder::new()
            .input_data("Foobar\n")
            .output_file_path(output_path_string.clone())
            .build();

        let OutputTarget::FilePath(path) = &config.output else {
            panic!("expected OutputTarget::FilePath");
        };
        assert_eq!(path, &output_path_string);
        assert_eq!(
            prompt_reply_with_config("Prompt: ", config).unwrap(),
            "Foobar"
        );
        assert_eq!(fs::read_to_string(&output_path).unwrap(), "Prompt: ");
    }

    #[test]
    fn writes_prompt_to_output_writer() {
        let mut output = Cursor::new(Vec::<u8>::new());
        let config = ConfigBuilder::new()
            .input_data("Foobar\n")
            .output_writer(&mut output)
            .build();

        assert!(matches!(&config.output, OutputTarget::Writer(_)));
        assert_eq!(
            prompt_reply_with_config("Prompt: ", config).unwrap(),
            "Foobar"
        );
        assert_eq!(output.into_inner().as_slice(), b"Prompt: ");
    }

    #[test]
    fn discards_prompt_output() {
        let config = ConfigBuilder::new()
            .input_data("Foobar\n")
            .output_discard()
            .build();

        assert!(matches!(&config.output, OutputTarget::Void));
        assert_eq!(
            prompt_reply_with_config("Prompt: ", config).unwrap(),
            "Foobar"
        );
    }
}
