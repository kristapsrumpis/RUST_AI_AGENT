use crate::{
    config::{AI_MODEL_NAME, AI_REQUEST_PORT, AI_REQUEST_URI},
    views::ai_request_view::{AiRequestBody, AiResponse},
};

use reqwest::Client;

pub async fn send_ai_request(prompt: &str) -> Result<String, String> {
    let url = format!("{}{}{}", AI_REQUEST_URI, AI_REQUEST_PORT, "/api/generate");

    let body = AiRequestBody {
        model: AI_MODEL_NAME,
        prompt: prompt,
    };

    let client = Client::new();

    let res = client
        .post(&url)
        .json(&body)
        .send()
        .await
        .map_err(|e| format!("Request failed: {}", e))?;

    if !res.status().is_success() {
        return Err(format!("Ai server error: {}", res.status()));
    };

    let parsed: AiResponse = res
        .json()
        .await
        .map_err(|e| format!("Failed to parse AI response: {}", e))?;

    Ok(parsed.response)
}
