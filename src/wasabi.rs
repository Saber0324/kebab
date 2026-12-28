pub use serde::{Deserialize, Serialize};
use thiserror::Error;

pub const WASABI_URL: &str = "http://localhost:2000";

#[derive(Serialize, Debug)]
pub struct ExecuteRequest<'a> {
    language: &'a str,
    code: &'a str,
    stdin: Option<&'a str>,
}

#[derive(Deserialize)]
pub struct Run {
    pub stdout: Option<String>,
    pub stderr: Option<String>,
    pub exit_code: Option<u8>,
}

#[derive(Error, Debug)]
#[expect(dead_code)]
pub enum ExecutionError {
    #[error("Failed to get or send the request to Wasabi\n")]
    ReqwestError(#[from] reqwest::Error),
    #[error("Execution timed out waiting for results\n")]
    Timeout,
}

pub async fn submit_code(
    client: &reqwest::Client,
    language: &str,
    code: &str,
    stdin: Option<&str>,
) -> Result<Run, ExecutionError> {
    let payload = ExecuteRequest {
        language,
        code,
        stdin,
    };

    let url = format!("{WASABI_URL}/v1/run");
    let res = client
        .post(&url)
        .json(&payload)
        .send()
        .await?
        .json::<Run>()
        .await?;

    Ok(res)
}

#[derive(Deserialize, Clone)]
pub struct Runtime {
    pub name: String,
    pub aliases: Option<Vec<String>>,
}

impl Runtime {
    pub async fn get_all(client: &reqwest::Client) -> Result<Vec<Self>, ExecutionError> {
        let res = client
            .get(format!("{WASABI_URL}/languages"))
            .send()
            .await?
            .json::<Vec<Self>>()
            .await?;

        Ok(res)
    }

    pub async fn get_by_name<'a>(client: &'a reqwest::Client, name: &'a str) -> Option<Self> {
        Self::get_all(client)
            .await
            .unwrap_or_default()
            .iter()
            .find(|r| r.name == name)
            .cloned()
    }
}
