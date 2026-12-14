use regex::RegexBuilder;
use thiserror::Error;

#[derive(Debug)]
pub struct Code {
    language: Language,
    body: String,
    stdin: Option<String>,
}

impl Code {
    pub fn new(
        language: &str,
        body: impl Into<String>,
        stdin: Option<String>,
    ) -> Result<Self, EvalError> {
        Ok(Self {
            language: language.parse()?,
            body: body.into(),
            stdin,
        })
    }

    pub fn get_language(&self) -> Language {
        self.language
    }

    pub fn get_code(&self) -> String {
        self.body.clone()
    }

    pub fn get_stdin(&self) -> Option<String> {
        self.stdin.clone()
    }

    pub fn from_code_blocks(input: &str) -> Result<Self, EvalError> {
        let pattern =
            r"```+\s*(?P<language>\S*)\n(?P<code>.*?)```+(?:\s*```+\s*\n?(?P<stdin>.*?)```+)?";

        let re = RegexBuilder::new(pattern)
            .dot_matches_new_line(true)
            .build()?;

        let caps = re.captures(input).ok_or(EvalError::ParseFailed)?;

        let language = caps
            .name("language")
            .map_or_else(|| "invalid", |m| m.as_str());

        let code = caps
            .name("code")
            .map_or_else(String::new, |m| m.as_str().to_string());

        let stdin = caps.name("stdin").map(|m| m.as_str().to_string());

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
