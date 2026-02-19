use serde::Serialize;
use tokio::sync::mpsc;

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Role {
    User,
    Assistant,
}

#[derive(Debug, Clone, Serialize)]
pub struct Message {
    pub role: Role,
    pub content: String,
}

#[derive(Debug, Serialize)]
pub struct MessagesRequest {
    pub model: String,
    pub max_tokens: u32,
    pub system: String,
    pub messages: Vec<Message>,
    pub stream: bool,
}

/// Events emitted by the streaming function
#[derive(Debug)]
pub enum StreamEvent {
    Token(String),
    Done,
    Error(String),
}

/// Streams a Messages API call, sending each text delta through the channel.
pub async fn stream_message(
    api_key: String,
    request: MessagesRequest,
    token_tx: mpsc::UnboundedSender<StreamEvent>,
) {
    let client = reqwest::Client::new();

    let mut response = match client
        .post("https://api.anthropic.com/v1/messages")
        .header("x-api-key", &api_key)
        .header("anthropic-version", "2023-06-01")
        .header("content-type", "application/json")
        .json(&request)
        .send()
        .await
    {
        Ok(resp) => resp,
        Err(e) => {
            let _ = token_tx.send(StreamEvent::Error(format!("Request failed: {}", e)));
            return;
        }
    };

    if !response.status().is_success() {
        let status = response.status();
        let body = response.text().await.unwrap_or_default();
        let _ = token_tx.send(StreamEvent::Error(format!("API error {}: {}", status, body)));
        return;
    }

    // Parse SSE from chunked response — accumulate into a line buffer
    let mut buffer = String::new();

    loop {
        match response.chunk().await {
            Ok(Some(chunk)) => {
                buffer.push_str(&String::from_utf8_lossy(&chunk));

                // Process complete lines from the buffer
                while let Some(pos) = buffer.find('\n') {
                    let line = buffer[..pos].trim_end_matches('\r').to_string();
                    buffer = buffer[pos + 1..].to_string();

                    if let Some(data) = line.strip_prefix("data: ") {
                        if data == "[DONE]" {
                            let _ = token_tx.send(StreamEvent::Done);
                            return;
                        }

                        if let Ok(parsed) = serde_json::from_str::<serde_json::Value>(data) {
                            match parsed.get("type").and_then(|t| t.as_str()) {
                                Some("content_block_delta") => {
                                    if let Some(text) = parsed
                                        .get("delta")
                                        .and_then(|d| d.get("text"))
                                        .and_then(|t| t.as_str())
                                    {
                                        let _ = token_tx.send(StreamEvent::Token(text.to_string()));
                                    }
                                }
                                Some("message_stop") => {
                                    let _ = token_tx.send(StreamEvent::Done);
                                    return;
                                }
                                Some("error") => {
                                    let msg = parsed
                                        .get("error")
                                        .and_then(|e| e.get("message"))
                                        .and_then(|m| m.as_str())
                                        .unwrap_or("Unknown API error");
                                    let _ = token_tx.send(StreamEvent::Error(msg.to_string()));
                                    return;
                                }
                                _ => {} // ignore ping, message_start, content_block_start, etc.
                            }
                        }
                    }
                }
            }
            Ok(None) => {
                // Stream ended
                let _ = token_tx.send(StreamEvent::Done);
                return;
            }
            Err(e) => {
                let _ = token_tx.send(StreamEvent::Error(format!("Stream error: {}", e)));
                return;
            }
        }
    }
}
