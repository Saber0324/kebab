use std::collections::BTreeMap;
use std::fmt::Write;

use crate::{
    code::{Code, EvalError},
    piston::submit_code,
};

pub struct Data {}
pub type Error = Box<dyn std::error::Error + Send + Sync>;
pub type Context<'a> = poise::Context<'a, Data, Error>;

const MAX_MESSAGE_LENGTH: usize = 2000;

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
pub use eval::evaluate;

#[expect(unreachable_code)]
pub mod eval {
    use super::{Code, Context, Error, EvalError, add_block, submit_code};
    /// Evaluates code
    ///
    /// Takes a codeblock annotated with the language to evaluate, \
    /// and an optional second codeblock for stdin.
    ///
    /// # Examples:
    /// !e \`\`\`py
    /// print(input("Say your name: "))
    /// \`\`\`\
    ///
    /// \`\`\`Kebab\`\`\`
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
        let extension = code.get_language().extension();
        let client = &reqwest::Client::new();
        let result = submit_code(
            client,
            language,
            code.get_code(),
            code.get_stdin(),
            &format!("main.{extension}"),
        )
        .await?;

        let mut response = format!(
            "Your eval has returned with code: {}\n\n",
            result.code.unwrap_or(1),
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

/// Shows the help menu
#[poise::command(slash_command, prefix_command, track_edits, category = "Information")]
pub async fn help(
    ctx: Context<'_>,
    #[description = "Command to be searched"] command: Option<String>,
) -> Result<(), Error> {
    let commands = &ctx.framework().options().commands;

    let Some(query) = command else {
        let mut groups: BTreeMap<&str, Vec<&str>> = BTreeMap::new();
        for cmd in commands {
            let category = cmd.category.as_deref().unwrap_or("Uncategorized");
            groups.entry(category).or_default().push(&cmd.name);
        }

        let mut response = String::from("Available commands:\n\n```diff\n");
        for (category, names) in groups {
            let marker = if category == "Uncategorized" {
                "-"
            } else {
                "+"
            };
            writeln!(response, "{category}:").expect("Should be able to write to response");
            for name in names {
                writeln!(response, "{marker} {name}").expect("Should be able to write to response");
            }
            response.push('\n');
        }
        response.push_str("```");
        ctx.reply(response).await?;

        return Ok(());
    };

    let found = commands.iter().find(|c| {
        c.name.eq_ignore_ascii_case(&query)
            || c.aliases.iter().any(|a| a.eq_ignore_ascii_case(&query))
    });

    let Some(cmd) = found else {
        ctx.reply("Command not found").await?;
        return Ok(());
    };

    let mut response = format!("# **{}**\n", cmd.name);
    if !cmd.aliases.is_empty() {
        writeln!(response, "-# *aliases: {}*", cmd.aliases.join(", "))?;
    }

    writeln!(
        response,
        "\n{}\n{}",
        cmd.description.as_deref().unwrap_or("No description"),
        cmd.help_text.as_deref().unwrap_or("")
    )
    .expect("Should be able to write to response");

    ctx.reply(response).await?;

    Ok(())
}
