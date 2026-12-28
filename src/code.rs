use std::sync::LazyLock;

use regex::{Regex, RegexBuilder};
use thiserror::Error;

#[derive(Debug)]
pub struct Code<'a> {
    language: Language,
    body: &'a str,
    stdin: Option<&'a str>,
}

static RE: LazyLock<Regex> = LazyLock::new(|| {
    let pattern =
        r"```+\s*(?P<language>\S*)\n(?P<code>.*?)```+(?:\s*```+\s*\n?(?P<stdin>.*?)```+)?";

    RegexBuilder::new(pattern)
        .dot_matches_new_line(true)
        .build()
        .expect("Unfallible")
});

impl<'a> Code<'a> {
    pub fn new(
        language: &'a str,
        body: &'a str,
        stdin: Option<&'a str>,
    ) -> Result<Self, EvalError> {
        Ok(Self {
            language: language.parse()?,
            body,
            stdin,
        })
    }

    pub fn get_language(&self) -> Language {
        self.language
    }

    pub fn get_code(&self) -> &str {
        self.body
    }

    pub fn get_stdin(&self) -> Option<&str> {
        self.stdin
    }

    pub fn from_code_blocks(input: &'a str) -> Result<Self, EvalError> {
        let caps = RE.captures(input).ok_or(EvalError::ParseFailed)?;

        let language = caps
            .name("language")
            .map_or_else(|| "invalid", |m| m.as_str());

        let code = caps.name("code").map_or_else(|| "invalid", |m| m.as_str());

        let stdin = caps.name("stdin").map(|m| m.as_str());

        Self::new(language, code, stdin)
    }
}

/// Generates an enum with all available languages.
///
/// It accepts 4 different ways of defining a language,
/// all inputs are str except identifier.
/// (identifier: name, extension, [aliases])
/// (identifier: name, extension)
/// (identifier: name, [aliases])
/// (identifier: name)
/// with the extension defaulting to the name in case that it is not provided separately.
///
/// It implements `FromStr` for Language, matching the name, extension or any alias.
macro_rules! languages {
    (@ext $name:literal) => { $name };
    (@ext $name:literal, $ext:literal) => { $ext };

    (
        $(
            $identifier:ident: $name:literal
                $(, $extension:literal)?
                $(, [$($alias:literal),* $(,)?])?
        );* $(;)?
    ) => {
        #[derive(Debug, Clone, Copy, PartialEq, Eq)]
        pub enum Language {
            $($identifier),*
        }

        impl Language {
            pub const ALL: &[Language] = &[$(Language::$identifier),*];

            pub fn name(self) -> &'static str {
                match self {
                    $(Self::$identifier => $name),*
                }
            }

            pub fn extension(self) -> &'static str {
                match self {
                    $(Self::$identifier => languages!(@ext $name $(, $extension)?)),*
                }
            }

            pub fn aliases(self) -> &'static [&'static str] {
                match self {
                    $(Self::$identifier => &[$($($alias),*)?]),*
                }
            }

            fn matches(self, s: &str) -> bool {
                s.eq_ignore_ascii_case(self.name())
                    || s.eq_ignore_ascii_case(self.extension())
                    || self.aliases().iter().any(|a| s.eq_ignore_ascii_case(a))
            }
        }

        impl std::str::FromStr for Language {
            type Err = EvalError;

            fn from_str(s: &str) -> Result<Self, EvalError> {
                Self::ALL
                    .iter()
                    .copied()
                    .find(|l| l.matches(s))
                    .ok_or_else(|| EvalError::UnsupportedLanguage(s.to_string()))
            }
        }
    };
}

languages! {
    Python: "python", "py";
    Go: "go", ["golang"];
    Rust: "rust", "rs";
    Brainfuck: "brainfuck", "bf";
    Java: "java";
    Lua: "lua";
    Zig: "zig";
    Bash: "bash", "sh";
    Odin: "odin";
    Cpp: "cpp", ["c++"];
    C: "c";
}

#[derive(Debug, Error)]
pub enum EvalError {
    #[error("Used unsuported language: {0}")]
    UnsupportedLanguage(String),
    #[error("Failed to parse code block")]
    ParseFailed,
    #[error("Failed to build regex")]
    BuildFailed(#[from] regex::Error),
    #[error("Correct usage example: \n!e \\`\\`\\`py\n\nprint('Hello, world!')\n\\`\\`\\`")]
    EmptyCodeBlock,
}
