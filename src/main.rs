use dotenv::dotenv;
use poise::{
    EditTracker,
    serenity_prelude::{self as serenity, ClientBuilder, builder::CreateAllowedMentions},
};
use reqwest::header::CONTENT_TYPE;
use reqwest::header::{HeaderMap, HeaderValue};
use std::time::Duration;

pub mod code;
pub use code::Language;
mod commands;
mod wasabi;

use commands::{Data, evaluate, help, usage};

use crate::commands::Error;
#[tokio::main]
async fn main() -> Result<(), Error> {
    let edit_tracker = Some(std::sync::Arc::from(EditTracker::for_timespan(
        Duration::from_mins(30),
    )));

    let allowed_mentions = CreateAllowedMentions::new()
        .everyone(false)
        .all_roles(false)
        .all_users(false);

    let client = {
        let mut headers = HeaderMap::new();
        headers.insert(CONTENT_TYPE, HeaderValue::from_static("application/json"));

        reqwest::Client::builder()
            .default_headers(headers)
            .build()?
    };

    let framework = poise::Framework::builder()
        .options(poise::FrameworkOptions {
            commands: vec![evaluate(), help(), usage()],
            prefix_options: poise::PrefixFrameworkOptions {
                prefix: Some("!".into()),
                edit_tracker,
                ..Default::default()
            },
            allowed_mentions: Some(allowed_mentions),
            ..Default::default()
        })
        .setup(|ctx, _ready, framework| {
            Box::pin(async move {
                poise::builtins::register_globally(ctx, &framework.options().commands).await?;
                Ok(Data { client })
            })
        })
        .build();

    dotenv().ok();
    let token = std::env::var("DISCORD_TOKEN").expect("missing DISCORD_TOKEN");
    let intents = serenity::GatewayIntents::non_privileged()
        | serenity::GatewayIntents::GUILD_MESSAGE_REACTIONS
        | serenity::GatewayIntents::DIRECT_MESSAGE_REACTIONS
        | serenity::GatewayIntents::MESSAGE_CONTENT;

    ClientBuilder::new(token, intents)
        .framework(framework)
        .await?
        .start()
        .await?;
    Ok(())
}
