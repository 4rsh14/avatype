//! Translation provider abstraction. Disabled by default: local ASR and
//! subtitle generation never need a provider, an account or an API key.
//! A provider is used only when the user explicitly configures one.
//! Providers receive cue text only and can never modify cue timing, IDs
//! or order — results are validated against the request before applying.

use std::collections::HashMap;

use serde::{Deserialize, Serialize};

use crate::error::{MediaError, Result};
use crate::subtitles::SubtitleDocument;

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct TranslationRequest {
    pub source_language: String,
    pub target_language: String,
    /// (cue_id, text) in document order.
    pub cues: Vec<(u64, String)>,
    /// Limited surrounding context (previous/next cue texts), read-only.
    #[serde(default)]
    pub context_before: Vec<String>,
    #[serde(default)]
    pub context_after: Vec<String>,
    /// Terminology dictionary: source term -> required target term.
    #[serde(default)]
    pub terminology: HashMap<String, String>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct TranslationResponse {
    /// (cue_id, translated text). Must cover exactly the requested IDs.
    pub cues: Vec<(u64, String)>,
}

pub trait TranslationProvider: Send + Sync {
    fn name(&self) -> &str;
    /// True when using this provider sends text off the device.
    fn is_external(&self) -> bool;
    fn translate_batch(&self, request: &TranslationRequest) -> Result<TranslationResponse>;
}

/// Deterministic offline mock for tests and UI plumbing checks. It does
/// not translate; it marks text so pipelines can be verified end to end.
pub struct MockProvider;

impl TranslationProvider for MockProvider {
    fn name(&self) -> &str {
        "mock"
    }
    fn is_external(&self) -> bool {
        false
    }
    fn translate_batch(&self, request: &TranslationRequest) -> Result<TranslationResponse> {
        Ok(TranslationResponse {
            cues: request
                .cues
                .iter()
                .map(|(id, text)| {
                    let mut out = format!("[{}] {}", request.target_language, text);
                    for (src, dst) in &request.terminology {
                        out = out.replace(src, dst);
                    }
                    (*id, out)
                })
                .collect(),
        })
    }
}

/// User-configured OpenAI-compatible chat-completions provider.
/// Constructed only from explicit user configuration; the API key is
/// read from the named environment variable at call time and is never
/// stored by AvaType. `endpoint` must be https unless it is loopback
/// (local model servers such as Ollama/LM Studio style endpoints).
pub struct OpenAiCompatibleProvider {
    pub endpoint: String,
    pub model: String,
    pub api_key_env: Option<String>,
}

impl OpenAiCompatibleProvider {
    pub fn new(endpoint: &str, model: &str, api_key_env: Option<String>) -> Result<Self> {
        let endpoint = endpoint.trim().trim_end_matches('/').to_string();
        let loopback = endpoint.starts_with("http://127.0.0.1")
            || endpoint.starts_with("http://localhost")
            || endpoint.starts_with("http://[::1]");
        if !endpoint.starts_with("https://") && !loopback {
            return Err(MediaError::InvalidArgument(
                "translation endpoint must be https:// (http only for loopback local servers)"
                    .into(),
            ));
        }
        if model.trim().is_empty() {
            return Err(MediaError::InvalidArgument(
                "translation model must not be empty".into(),
            ));
        }
        Ok(Self {
            endpoint,
            model: model.to_string(),
            api_key_env,
        })
    }
}

impl TranslationProvider for OpenAiCompatibleProvider {
    fn name(&self) -> &str {
        "openai_compatible"
    }
    fn is_external(&self) -> bool {
        !(self.endpoint.contains("127.0.0.1")
            || self.endpoint.contains("localhost")
            || self.endpoint.contains("[::1]"))
    }
    fn translate_batch(&self, request: &TranslationRequest) -> Result<TranslationResponse> {
        let items: Vec<serde_json::Value> = request
            .cues
            .iter()
            .map(|(id, text)| serde_json::json!({"id": id, "text": text}))
            .collect();
        let terminology = if request.terminology.is_empty() {
            String::new()
        } else {
            format!(
                " Use this terminology exactly: {}.",
                serde_json::to_string(&request.terminology).unwrap_or_default()
            )
        };
        let prompt = format!(
            "Translate subtitle cues from {} to {}. Reply with ONLY a JSON array of \
             {{\"id\": number, \"text\": string}} objects, one per input cue, same ids, \
             same order. Do not add timestamps or explanations.{} Input: {}",
            request.source_language,
            request.target_language,
            terminology,
            serde_json::to_string(&items).unwrap_or_default()
        );
        let body = serde_json::json!({
            "model": self.model,
            "messages": [{"role": "user", "content": prompt}],
            "temperature": 0.2,
        });
        let url = format!("{}/chat/completions", self.endpoint);
        let mut req = ureq::post(&url)
            .set("Content-Type", "application/json")
            .timeout(std::time::Duration::from_secs(120));
        if let Some(env_name) = &self.api_key_env {
            let key = std::env::var(env_name).map_err(|_| {
                MediaError::Translation(format!(
                    "API key environment variable {env_name} is not set"
                ))
            })?;
            if !key.is_empty() {
                req = req.set("Authorization", &format!("Bearer {key}"));
            }
        }
        let resp = req
            .send_json(body)
            .map_err(|e| MediaError::Translation(format!("provider request failed: {e}")))?;
        let value: serde_json::Value = resp
            .into_json()
            .map_err(|e| MediaError::Translation(format!("provider response not JSON: {e}")))?;
        let content = value["choices"][0]["message"]["content"]
            .as_str()
            .ok_or_else(|| MediaError::Translation("provider response missing content".into()))?;
        parse_provider_cues(content)
    }
}

fn parse_provider_cues(content: &str) -> Result<TranslationResponse> {
    let trimmed = content.trim();
    let json_text = trimmed
        .strip_prefix("```json")
        .or_else(|| trimmed.strip_prefix("```"))
        .map(|s| s.trim_end_matches("```").trim())
        .unwrap_or(trimmed);
    let parsed: Vec<serde_json::Value> = serde_json::from_str(json_text).map_err(|e| {
        MediaError::Translation(format!("provider did not return a JSON cue array: {e}"))
    })?;
    let mut cues = Vec::new();
    for item in parsed {
        let id = item["id"].as_u64().ok_or_else(|| {
            MediaError::Translation("provider cue missing numeric id".into())
        })?;
        let text = item["text"].as_str().ok_or_else(|| {
            MediaError::Translation("provider cue missing text".into())
        })?;
        cues.push((id, text.to_string()));
    }
    Ok(TranslationResponse { cues })
}

/// Validate a provider response against the request: exact ID set, no
/// duplicates, no missing, non-empty text. Timing is never touched here.
pub fn validate_response(
    request: &TranslationRequest,
    response: &TranslationResponse,
) -> Result<()> {
    let wanted: std::collections::HashSet<u64> =
        request.cues.iter().map(|(id, _)| *id).collect();
    let mut seen = std::collections::HashSet::new();
    for (id, text) in &response.cues {
        if !wanted.contains(id) {
            return Err(MediaError::Translation(format!(
                "provider returned unknown cue id {id}"
            )));
        }
        if !seen.insert(*id) {
            return Err(MediaError::Translation(format!(
                "provider returned duplicate cue id {id}"
            )));
        }
        if text.trim().is_empty() {
            return Err(MediaError::Translation(format!(
                "provider returned empty text for cue {id}"
            )));
        }
    }
    if seen.len() != wanted.len() {
        let missing: Vec<u64> = wanted.difference(&seen).copied().collect();
        return Err(MediaError::Translation(format!(
            "provider missed cue ids {missing:?}"
        )));
    }
    Ok(())
}

#[derive(Clone, Debug)]
pub struct TranslateOptions {
    pub batch_size: usize,
    pub context_cues: usize,
    pub terminology: HashMap<String, String>,
    /// Retries per batch, independent of other batches.
    pub batch_retries: usize,
}

impl Default for TranslateOptions {
    fn default() -> Self {
        Self {
            batch_size: 20,
            context_cues: 2,
            terminology: HashMap::new(),
            batch_retries: 1,
        }
    }
}

/// Translate a document in batches. On success returns a new document with
/// identical cue ids/order/timestamps and `translated` filled in. A batch
/// that fails after retries aborts with the batch range in the error;
/// already-translated batches are not silently half-applied to the input
/// (the input document is never mutated).
pub fn translate_document(
    provider: &dyn TranslationProvider,
    doc: &SubtitleDocument,
    target_language: &str,
    opts: &TranslateOptions,
    cancel: &std::sync::atomic::AtomicBool,
    progress: &mut dyn FnMut(usize, usize),
) -> Result<SubtitleDocument> {
    if target_language.trim().is_empty() {
        return Err(MediaError::InvalidArgument(
            "target language must not be empty".into(),
        ));
    }
    let batch_size = opts.batch_size.max(1);
    let mut out = doc.clone();
    let total = doc.cues.len();
    let mut done = 0usize;
    for (batch_idx, chunk) in doc.cues.chunks(batch_size).enumerate() {
        if cancel.load(std::sync::atomic::Ordering::Relaxed) {
            return Err(MediaError::Cancelled);
        }
        let start = batch_idx * batch_size;
        let context_before: Vec<String> = doc.cues[..start]
            .iter()
            .rev()
            .take(opts.context_cues)
            .map(|c| c.original.clone())
            .collect();
        let context_after: Vec<String> = doc.cues[start + chunk.len()..]
            .iter()
            .take(opts.context_cues)
            .map(|c| c.original.clone())
            .collect();
        let request = TranslationRequest {
            source_language: doc.language.clone(),
            target_language: target_language.to_string(),
            cues: chunk.iter().map(|c| (c.id, c.original.clone())).collect(),
            context_before,
            context_after,
            terminology: opts.terminology.clone(),
        };
        let mut last_err = None;
        let mut response = None;
        for _ in 0..=opts.batch_retries {
            match provider.translate_batch(&request) {
                Ok(resp) => match validate_response(&request, &resp) {
                    Ok(()) => {
                        response = Some(resp);
                        break;
                    }
                    Err(e) => last_err = Some(e),
                },
                Err(e) => last_err = Some(e),
            }
        }
        let response = response.ok_or_else(|| {
            MediaError::Translation(format!(
                "batch {} (cues {}..{}) failed: {}",
                batch_idx,
                start,
                start + chunk.len(),
                last_err
                    .map(|e| e.to_string())
                    .unwrap_or_else(|| "unknown".into())
            ))
        })?;
        let by_id: HashMap<u64, String> = response.cues.into_iter().collect();
        for cue in out.cues.iter_mut().filter(|c| by_id.contains_key(&c.id)) {
            cue.translated = by_id.get(&cue.id).cloned();
        }
        done += chunk.len();
        progress(done, total);
    }
    out.translated_language = Some(target_language.to_string());
    out.validate()?;
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::subtitles::Cue;
    use std::sync::atomic::AtomicBool;

    fn doc() -> SubtitleDocument {
        SubtitleDocument {
            language: "fa".into(),
            translated_language: None,
            cues: (1..=5u64)
                .map(|i| Cue {
                    id: i,
                    start_ms: (i - 1) * 2000,
                    end_ms: (i - 1) * 2000 + 1500,
                    original: format!("متن {i} AvaType"),
                    translated: None,
                    speaker: None,
                    style: None,
                })
                .collect(),
        }
    }

    #[test]
    fn mock_translation_preserves_timing_and_ids() {
        let d = doc();
        let mut terminology = HashMap::new();
        terminology.insert("AvaType".to_string(), "آواتایپ".to_string());
        let out = translate_document(
            &MockProvider,
            &d,
            "en",
            &TranslateOptions {
                batch_size: 2,
                terminology,
                ..Default::default()
            },
            &AtomicBool::new(false),
            &mut |_, _| {},
        )
        .unwrap();
        assert_eq!(out.cues.len(), 5);
        for (a, b) in d.cues.iter().zip(&out.cues) {
            assert_eq!(a.id, b.id);
            assert_eq!(a.start_ms, b.start_ms);
            assert_eq!(a.end_ms, b.end_ms);
            assert!(b.translated.as_ref().unwrap().contains("آواتایپ"));
        }
        assert_eq!(out.translated_language.as_deref(), Some("en"));
    }

    struct BrokenProvider;
    impl TranslationProvider for BrokenProvider {
        fn name(&self) -> &str {
            "broken"
        }
        fn is_external(&self) -> bool {
            false
        }
        fn translate_batch(&self, request: &TranslationRequest) -> Result<TranslationResponse> {
            // Duplicate + missing IDs must be rejected.
            Ok(TranslationResponse {
                cues: vec![
                    (request.cues[0].0, "x".into()),
                    (request.cues[0].0, "y".into()),
                ],
            })
        }
    }

    #[test]
    fn invalid_provider_response_rejected() {
        let err = translate_document(
            &BrokenProvider,
            &doc(),
            "en",
            &TranslateOptions::default(),
            &AtomicBool::new(false),
            &mut |_, _| {},
        )
        .unwrap_err();
        assert_eq!(err.kind(), "translation_failed");
    }

    #[test]
    fn endpoint_must_be_https_or_loopback() {
        assert!(OpenAiCompatibleProvider::new("http://example.com/v1", "m", None).is_err());
        assert!(OpenAiCompatibleProvider::new("http://127.0.0.1:11434/v1", "m", None).is_ok());
        assert!(OpenAiCompatibleProvider::new("https://api.example.com/v1", "m", None).is_ok());
    }
}
