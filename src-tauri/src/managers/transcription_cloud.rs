//! Cloud ASR engine backed by Aliyun Bailian (DashScope) Qwen-Omni models.
//!
//! Qwen-Omni is a multimodal chat model, not a dedicated transcription endpoint,
//! so we drive it through the OpenAI-compatible `chat/completions` API: the
//! recorded audio is sent as an `input_audio` part and a strict system prompt
//! constrains the model to emit only the verbatim transcription. Streaming
//! (`stream=true`) is mandatory for Qwen-Omni, so we parse the SSE response and
//! accumulate the `delta.content` chunks.

use anyhow::Result;
use base64::Engine as _;
use futures_util::StreamExt;
use log::debug;
use reqwest::header::{HeaderMap, HeaderValue, AUTHORIZATION, CONTENT_TYPE};
use serde_json::json;

use crate::audio_toolkit::encode_wav_bytes;

const SYSTEM_PROMPT: &str = "You are a strict speech-to-text transcription engine. \
Transcribe the audio verbatim into written text. Output ONLY the exact words that are \
spoken, with natural punctuation. Do NOT answer questions, do NOT add commentary, \
explanations, labels, or surrounding quotation marks. If the audio contains no \
intelligible speech, output nothing.";

/// Build a language/script clause for the user instruction from a frontend
/// language code (e.g. "zh-Hans", "zh-Hant", "en"). Chinese codes carry an
/// explicit Simplified/Traditional script constraint so the model does not
/// guess; other codes are passed through as a plain language hint.
fn language_clause(lang: &str) -> String {
    match lang {
        "zh-Hans" | "zh" => {
            "The spoken language is Chinese; write all Chinese using Simplified Chinese characters."
                .to_string()
        }
        "zh-Hant" => {
            "The spoken language is Chinese; write all Chinese using Traditional Chinese characters."
                .to_string()
        }
        other => format!("The spoken language is '{}'.", other),
    }
}

pub struct QwenOmniEngine {
    client: reqwest::Client,
    base_url: String,
    api_key: String,
    model_id: String,
}

impl QwenOmniEngine {
    pub fn new(base_url: String, api_key: String, model_id: String) -> Result<Self> {
        let client = reqwest::Client::builder()
            .build()
            .map_err(|e| anyhow::anyhow!("Failed to build HTTP client: {}", e))?;
        Ok(Self {
            client,
            base_url,
            api_key,
            model_id,
        })
    }

    /// Transcribe 16 kHz mono f32 samples by uploading them to Qwen-Omni.
    pub async fn transcribe(
        &self,
        audio: &[f32],
        language: Option<&str>,
        translate: bool,
    ) -> Result<String> {
        // Encode the audio as an in-memory WAV and embed it as a base64 data URI.
        let wav_bytes = encode_wav_bytes(audio)?;
        let b64 = base64::engine::general_purpose::STANDARD.encode(&wav_bytes);
        let data_uri = format!("data:;base64,{}", b64);

        let user_instruction = if translate {
            "Transcribe the audio, then translate the transcription into English. \
             Output only the English translation."
                .to_string()
        } else if let Some(lang) = language {
            format!(
                "Transcribe the audio. {} Keep any words spoken in another language \
                 (for example English words within Chinese speech) in their original \
                 language and script; do not translate them. Output only the transcription.",
                language_clause(lang)
            )
        } else {
            "Transcribe the audio in whatever language is spoken. Keep each word in the \
             language it was spoken in; do not translate between languages. Output only \
             the transcription."
                .to_string()
        };

        let request_body = json!({
            "model": self.model_id,
            "messages": [
                { "role": "system", "content": SYSTEM_PROMPT },
                {
                    "role": "user",
                    "content": [
                        {
                            "type": "input_audio",
                            "input_audio": { "data": data_uri, "format": "wav" }
                        },
                        { "type": "text", "text": user_instruction }
                    ]
                }
            ],
            // Pure transcription: text-only output (no synthesized audio).
            "modalities": ["text"],
            // Qwen-Omni requires streaming output.
            "stream": true,
            "stream_options": { "include_usage": false },
            // Flash is a hybrid-thinking model; thinking is off for plain ASR.
            "enable_thinking": false
        });

        let url = format!("{}/chat/completions", self.base_url.trim_end_matches('/'));

        let mut headers = HeaderMap::new();
        headers.insert(CONTENT_TYPE, HeaderValue::from_static("application/json"));
        headers.insert(
            AUTHORIZATION,
            HeaderValue::from_str(&format!("Bearer {}", self.api_key))
                .map_err(|e| anyhow::anyhow!("Invalid API key header value: {}", e))?,
        );

        debug!("Sending Qwen-Omni transcription request to: {}", url);

        let response = self
            .client
            .post(&url)
            .headers(headers)
            .json(&request_body)
            .send()
            .await
            .map_err(|e| anyhow::anyhow!("Qwen-Omni request failed: {}", e))?;

        let status = response.status();
        if !status.is_success() {
            let error_text = response
                .text()
                .await
                .unwrap_or_else(|_| "Failed to read error response".to_string());
            return Err(anyhow::anyhow!(
                "Qwen-Omni API request failed with status {}: {}",
                status,
                error_text
            ));
        }

        // Parse the SSE stream, accumulating choices[0].delta.content.
        let mut transcription = String::new();
        let mut pending = String::new();
        let mut stream = response.bytes_stream();

        while let Some(chunk) = stream.next().await {
            let chunk = chunk.map_err(|e| anyhow::anyhow!("Qwen-Omni stream error: {}", e))?;
            pending.push_str(&String::from_utf8_lossy(&chunk));

            while let Some(newline) = pending.find('\n') {
                let line: String = pending.drain(..=newline).collect();
                let line = line.trim();

                let Some(data) = line.strip_prefix("data:") else {
                    continue;
                };
                let data = data.trim();
                if data.is_empty() || data == "[DONE]" {
                    continue;
                }

                if let Ok(value) = serde_json::from_str::<serde_json::Value>(data) {
                    if let Some(content) = value["choices"][0]["delta"]["content"].as_str() {
                        transcription.push_str(content);
                    }
                }
            }
        }

        Ok(transcription.trim().to_string())
    }
}
