use std::fmt::Write;

use crate::{
    code::{Code, EvalError},
    wasabi::submit_code,
};

use super::{Context, Error, MAX_MESSAGE_LENGTH};

fn santinize(text: &str) -> String {
    text.replace("```", "`\u{200b}``")
}

fn add_block(response: &mut String, label: &str, body: &str) {
    let santinized = santinize(body);
    let _ = write!(response, "{label}```\n{santinized}\n```");
    if response.len() >= MAX_MESSAGE_LENGTH {
        response.truncate(1850);
        response.push_str("\n\n(Truncated)");
    }
}

// To shut up a warning from the macro expansion
pub use fuck_you_clippy::evaluate;

#[expect(unreachable_code)]
pub mod fuck_you_clippy {
    use super::{Code, Context, Error, EvalError, add_block, submit_code};
    use reqwest::Client;
    use reqwest::header::CONTENT_TYPE;
    use reqwest::header::{HeaderMap, HeaderValue};
    use std::sync::LazyLock;

    static CLIENT: LazyLock<Client> = LazyLock::new(|| {
        let mut headers = HeaderMap::new();
        headers.insert(CONTENT_TYPE, HeaderValue::from_static("application/json"));

        Client::builder()
            .default_headers(headers)
            .build()
            .expect("Couldn't create client")
    });

    #[expect(clippy::doc_markdown)]
    /// Evaluates code
    ///
    /// Takes a codeblock annotated with the language to evaluate, \
    /// and an optional second codeblock for stdin.
    ///
    /// # Usage:
    /// !evaluate ```py
    /// print(input("Say your name: "))
    /// ```
    /// ```Kebab```
    #[poise::command(
        prefix_command,
        track_edits,
        category = "Utility",
        aliases("e", "eval")
    )]
    pub async fn evaluate(
        ctx: Context<'_>,
        #[description = "Code to be executed"]
        #[rest]
        code: Option<String>,
    ) -> Result<(), Error> {
        let raw = code.ok_or(EvalError::EmptyCodeBlock)?;
        let code = Code::from_code_blocks(raw.as_str())?;

        let language = code.get_language().name();
        let result =
            submit_code(&CLIENT.clone(), language, code.get_code(), code.get_stdin()).await?;

        let mut response = format!(
            "Your eval has returned with code: {}\n\n",
            result.exit_code.unwrap_or(1),
        );

        if let Some(stderr) = result.stderr.as_ref().filter(|s| !s.trim().is_empty()) {
            add_block(&mut response, "stderr:", stderr.trim());
        }

        match result.stdout.filter(|s| !s.trim().is_empty()) {
            Some(stdout) => add_block(&mut response, "", stdout.trim()),
            None => {
                if result.stderr.is_none_or(|s| s.trim().is_empty()) {
                    add_block(&mut response, "", "No output");
                }
            }
        }

        ctx.reply(response).await?;

        Ok(())
    }
}
