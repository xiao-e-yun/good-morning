use thiserror::Error;

#[derive(Error, Debug)]
pub enum GoodMorningError {
    #[error("Variable '{name}' not found in arguments")]
    VariableNotFound { name: String },

    #[error("Cannot add more flags")]
    TooManyFlags,

    #[error("Invalid escape sequence at end of template")]
    InvalidEscapeSequence,

    #[error("Invalid variable name in template")]
    InvalidVariableName,

    #[error("Expected closing '}}' for variable, found '{found}'")]
    UnclosedVariable { found: String },

    #[error("Expected closing '}}' for variable, found end of template")]
    UnclosedVariableEof,

    #[error("Unknown modifier: {name}")]
    UnknownModifier { name: String },

    #[error("IO error: {0}")]
    Io(#[from] std::io::Error),
}

pub type Result<T> = std::result::Result<T, GoodMorningError>;
