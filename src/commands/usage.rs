use super::help::{find_command, split_usage};
use super::{Context, Error};
use crate::wasabi::Runtime;
use futures::{StreamExt, stream};
use poise::CreateReply;
use poise::serenity_prelude::CreateEmbed;

async fn languages_line(client: &reqwest::Client) -> Option<String> {
    let languages = Runtime::get_all(client)
        .await
        .ok()?
        .iter()
        .map(|l| format!("`{}`", l.name))
        .collect::<Vec<_>>()
        .join(", ");

    Some(languages)
}

fn title_case(s: &str) -> String {
    s.split_whitespace()
        .map(|word| {
            let mut chars = word.chars();
            match chars.next() {
                Some(first) => first.to_uppercase().chain(chars).collect::<String>(),
                None => String::new(),
            }
        })
        .collect::<Vec<_>>()
        .join(" ")
}

/// Creates an embed for the usage of a command.
///
/// On 'evaluate' command, also lists the available commands.
async fn usage_embed<U, E>(cmd: &poise::Command<U, E>, ctx: Context<'_>) -> Option<CreateEmbed> {
    let (_, usage) = split_usage(cmd.help_text.as_deref().unwrap_or(""));
    let body = usage.split_once('\n').map_or("", |(_, b)| b.trim());
    let languages = if cmd.name == "evaluate" {
        languages_line(&ctx.data().client).await
    } else {
        None
    };

    if body.is_empty() && languages.is_none() {
        return None;
    }

    let mut embed = CreateEmbed::new().title(title_case(&cmd.name));
    if !body.is_empty() {
        embed = embed.description(body);
    }
    if let Some(languages) = languages {
        embed = embed.field("Available languages", languages, false);
    }
    Some(embed)
}

/// Shows usage examples for commands
#[poise::command(slash_command, prefix_command, track_edits, category = "Information")]
pub async fn usage(
    ctx: Context<'_>,
    #[description = "Command to show usage for"] command: Option<String>,
) -> Result<(), Error> {
    let commands = &ctx.framework().options().commands;
    let mut command_name = None;

    let embeds: Vec<CreateEmbed> = match command {
        Some(query) => {
            let Some(cmd) = find_command(commands, &query) else {
                ctx.reply("Command not found").await?;
                return Ok(());
            };
            command_name = Some(cmd.name.to_string());
            usage_embed(cmd, ctx).await.into_iter().collect()
        }
        None => {
            stream::iter(commands)
                .filter_map(|c| usage_embed(c, ctx))
                .collect()
                .await
        }
    };

    if embeds.is_empty() {
        let msg = match &command_name {
            Some(name) => format!("`{name}` has no usage section"),
            None => "No usage information available".to_string(),
        };
        ctx.reply(msg).await?;
        return Ok(());
    }

    for embed in embeds {
        ctx.send(CreateReply::default().embed(embed)).await?;
    }
    Ok(())
}
