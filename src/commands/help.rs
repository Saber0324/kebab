use super::{Context, Error};
use std::collections::BTreeMap;
use std::fmt::{self, Write};

#[derive(Clone, Copy)]
enum Style {
    Rust,
    Python,
    Go,
    C,
}

impl Style {
    const ALL: [Self; 4] = [Self::Rust, Self::Python, Self::Go, Self::C];

    fn random() -> Self {
        Self::ALL[rand::random_range(0..Self::ALL.len())]
    }

    fn fence(self) -> &'static str {
        match self {
            Self::Rust => "rust",
            Self::Python => "py",
            Self::Go => "go",
            Self::C => "c",
        }
    }

    fn comment(self) -> &'static str {
        if matches!(self, Self::Python) {
            "#"
        } else {
            "//"
        }
    }

    fn header(self, name: &str) -> String {
        match self {
            Self::Rust => format!("fn {name}() {{"),
            Self::Python => format!("def {name}:"),
            Self::Go => format!("func {name}() {{"),
            Self::C => format!("void {name}() {{"),
        }
    }

    fn aliases<S: AsRef<str> + std::fmt::Display>(self, list: &[S]) -> String {
        let q = list
            .iter()
            .map(|a| format!("\"{a}\""))
            .collect::<Vec<_>>()
            .join(", ");
        match self {
            Self::Rust => format!("\t\tlet aliases = [{q}];"),
            Self::Python => format!("\t\taliases = [{q}]"),
            Self::Go => format!("\t\tvar aliases = []string{{{q}}}"),
            Self::C => format!("\t\tconst char *aliases[] = {{{q}}};"),
        }
    }

    fn category(self, cat: &str) -> String {
        match self {
            Self::Rust => format!("\t\tlet category = \"{cat}\";\n}}"),
            Self::Python => format!("\t\tcategory = \"{cat}\""),
            Self::Go => format!("\t\tvar category = \"{cat}\"\n}}"),
            Self::C => format!("\t\tconst char *category = \"{cat}\";\n}};"),
        }
    }
}

/// Split docstring text at the `# Usage` heading.
/// Returns (`before`, `from_heading_onward`).
pub(super) fn split_usage(text: &str) -> (&str, &str) {
    let mut offset = 0;
    for line in text.split_inclusive('\n') {
        if line.trim_start().starts_with("# Usage") {
            return (&text[..offset], &text[offset..]);
        }
        offset += line.len();
    }
    (text, "")
}
pub(super) fn find_command<'a, U, E>(
    commands: &'a [poise::Command<U, E>],
    query: &str,
) -> Option<&'a poise::Command<U, E>> {
    commands.iter().find(|c| {
        c.name.eq_ignore_ascii_case(query)
            || c.aliases.iter().any(|a| a.eq_ignore_ascii_case(query))
    })
}

fn command_help<U, E>(cmd: &poise::Command<U, E>) -> Result<String, fmt::Error> {
    let style = Style::random();
    let (body, _) = split_usage(cmd.help_text.as_deref().unwrap_or(""));

    let mut out = format!("```{}\n", style.fence());

    writeln!(out, "{}", style.header(&cmd.name))?;
    if !cmd.aliases.is_empty() {
        writeln!(out, "{}", style.aliases(&cmd.aliases))?;
    }
    if let Some(cat) = cmd.category.as_deref() {
        writeln!(out, "{}", style.category(cat))?;
    }
    writeln!(out)?;

    let c = style.comment();
    let description = cmd.description.as_deref().unwrap_or("No description");
    for line in std::iter::once(description).chain(body.trim().lines()) {
        if line.trim().is_empty() {
            writeln!(out, "{c}")?;
        } else {
            // A stray fence in the prose would close the block early.
            writeln!(out, "{c} {}", line.replace("```", "'''"))?;
        }
    }

    out.push_str("```");
    Ok(out)
}

fn command_list<U, E>(commands: &[poise::Command<U, E>]) -> Result<String, fmt::Error> {
    let mut groups: BTreeMap<&str, Vec<&str>> = BTreeMap::new();
    for cmd in commands {
        let category = cmd.category.as_deref().unwrap_or("Uncategorized");
        groups.entry(category).or_default().push(&cmd.name);
    }

    let mut body = String::new();
    for (category, names) in groups {
        let marker = if category == "Uncategorized" {
            "-"
        } else {
            "+"
        };
        writeln!(body, "{category}:")?;
        for name in names {
            writeln!(body, "{marker} {name}")?;
        }
        body.push('\n');
    }

    Ok(format!(
        "Available commands:\n\n```diff\n{}\n```",
        body.trim_end()
    ))
}

/// Shows the help menu
#[poise::command(slash_command, prefix_command, track_edits, category = "Information")]
pub async fn help(
    ctx: Context<'_>,
    #[description = "Command to be searched"] command: Option<String>,
) -> Result<(), Error> {
    let commands = &ctx.framework().options().commands;

    let reply = match command {
        None => command_list(commands)?,
        Some(query) => match find_command(commands, &query) {
            Some(cmd) => command_help(cmd)?,
            None => "Command not found".to_string(),
        },
    };

    ctx.reply(reply).await?;
    Ok(())
}
