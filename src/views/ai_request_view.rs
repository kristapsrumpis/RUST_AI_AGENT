use serde::{Deserialize, Serialize};

#[derive(Serialize)]
pub struct AiRequestBody<'a> {
    pub model: &'a str,
    pub prompt: &'a str,
}

#[derive(Deserialize)]
pub struct AiResponse {
    pub response: String,
}
