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

/// Local offline translation provider (0.6.0): TinyTranslate
/// primary any-to-any with Bergamot fa<->en as light/fast
/// fallback, the same engines/packs as dictation speech
/// translation (`avatype_core::translation::LocalTranslator`),
/// adapted to the subtitle provider trait. No text leaves the
/// device; the direction's model must already be downloaded
/// (explicit user consent in the shells /
/// `avatype-agent translate download`), otherwise every cue fails
/// with the model-missing reason instead of silently passing
/// source text through as a "translation".
pub struct LocalTranslationProvider {
    translator: avatype_core::translation::LocalTranslator,
    name: &'static str,
}

impl LocalTranslationProvider {
    pub fn new(
        model_dir: &std::path::Path,
        engine: avatype_core::translation::TranslationEngine,
    ) -> Result<Self> {
        use avatype_core::translation::TranslationEngine;
        Ok(Self {
            translator: avatype_core::translation::LocalTranslator::with_config(
                model_dir,
                engine,
                avatype_core::translation::DEFAULT_BEAM,
            )
            .map_err(|e| MediaError::Translation(e.to_string()))?,
            name: match engine {
                TranslationEngine::Auto => "local",
                TranslationEngine::TinyTranslate => "tinytranslate",
                TranslationEngine::Bergamot => "bergamot",
            },
        })
    }
}

impl TranslationProvider for LocalTranslationProvider {
    fn name(&self) -> &str {
        self.name
    }
    fn is_external(&self) -> bool {
        false
    }
    fn translate_batch(&self, request: &TranslationRequest) -> Result<TranslationResponse> {
        use avatype_core::translation::TextTranslator;
        let mut cues = Vec::with_capacity(request.cues.len());
        for (id, text) in &request.cues {
            let translated = self
                .translator
                .translate(text, &request.source_language, &request.target_language)
                .map_err(|e| MediaError::Translation(e.to_string()))?;
            cues.push((*id, translated));
        }
        Ok(TranslationResponse { cues })
    }
}

/// Backwards-compatible name for the Bergamot-only provider.
pub type BergamotProvider = LocalTranslationProvider;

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

/// Parsed endpoint authority: scheme + host, nothing else trusted.
/// Hand-rolled (no `url` dependency) but strict: the host is taken
/// from the authority component only, so `localhost` appearing in a
/// subdomain, path, query or userinfo never counts as loopback.
struct EndpointAuthority {
    scheme: String,
    host: String,
    has_userinfo: bool,
}

fn parse_endpoint_authority(endpoint: &str) -> Option<EndpointAuthority> {
    let (scheme, rest) = endpoint.trim().split_once("://")?;
    if scheme.is_empty()
        || !scheme
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'+' | b'-' | b'.'))
    {
        return None;
    }
    // Authority ends at the first path/query/fragment delimiter.
    let authority = rest
        .split(['/', '?', '#'])
        .next()
        .filter(|a| !a.is_empty())?;
    // Userinfo, if present, is everything before the LAST '@'
    // (RFC 3986); the host is what follows it.
    let (has_userinfo, host_port) = match authority.rsplit_once('@') {
        Some((_, after)) => (true, after),
        None => (false, authority),
    };
    let host = if let Some(bracketed) = host_port.strip_prefix('[') {
        // IPv6 literal: [::1] or [::1]:port. Zone ids are rejected
        // by the Ipv6Addr parse in host_is_loopback.
        let (addr, tail) = bracketed.split_once(']')?;
        if !tail.is_empty() {
            let port = tail.strip_prefix(':')?;
            if port.is_empty() || !port.bytes().all(|b| b.is_ascii_digit()) {
                return None;
            }
        }
        addr.to_string()
    } else {
        let (host, port) = match host_port.split_once(':') {
            Some((h, p)) => (h, Some(p)),
            None => (host_port, None),
        };
        if let Some(port) = port {
            if port.is_empty() || !port.bytes().all(|b| b.is_ascii_digit()) {
                return None;
            }
        }
        if host.is_empty()
            || host
                .bytes()
                .any(|b| b.is_ascii_whitespace() || matches!(b, b'%' | b'\\'))
        {
            return None;
        }
        host.to_string()
    };
    Some(EndpointAuthority {
        scheme: scheme.to_ascii_lowercase(),
        host,
        has_userinfo,
    })
}

/// True only for an exact loopback host: `localhost` (optional
/// trailing dot, any case), an IPv4 address in 127.0.0.0/8, or the
/// IPv6 loopback `::1`. Non-canonical numeric forms (`2130706433`,
/// `0x7f000001`, `127.1`) deliberately do NOT count: they are
/// treated as external, the safe direction for consent checks.
fn host_is_loopback(host: &str) -> bool {
    let host = host.trim_end_matches('.');
    if host.eq_ignore_ascii_case("localhost") {
        return true;
    }
    if let Ok(ip) = host.parse::<std::net::Ipv4Addr>() {
        return ip.is_loopback();
    }
    if let Ok(ip) = host.parse::<std::net::Ipv6Addr>() {
        return ip.is_loopback();
    }
    false
}

fn endpoint_is_loopback(endpoint: &str) -> bool {
    parse_endpoint_authority(endpoint)
        .map(|a| host_is_loopback(&a.host))
        .unwrap_or(false)
}

impl OpenAiCompatibleProvider {
    pub fn new(endpoint: &str, model: &str, api_key_env: Option<String>) -> Result<Self> {
        let endpoint = endpoint.trim().trim_end_matches('/').to_string();
        let authority = parse_endpoint_authority(&endpoint).ok_or_else(|| {
            MediaError::InvalidArgument(
                "translation endpoint is not a valid http(s) URL with a host".into(),
            )
        })?;
        if authority.has_userinfo {
            return Err(MediaError::InvalidArgument(
                "translation endpoint must not contain userinfo/credentials in the URL; \
                 pass the API key via the named environment variable instead"
                    .into(),
            ));
        }
        let loopback = host_is_loopback(&authority.host);
        if authority.scheme != "https" && !(authority.scheme == "http" && loopback) {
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
        // Exact host comparison on the parsed authority — never a
        // substring search. An unparseable endpoint counts as
        // external (consent required), the safe direction. This
        // must hold even for a provider built via the pub fields
        // without going through `new`.
        !endpoint_is_loopback(&self.endpoint)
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
        let id = item["id"]
            .as_u64()
            .ok_or_else(|| MediaError::Translation("provider cue missing numeric id".into()))?;
        let text = item["text"]
            .as_str()
            .ok_or_else(|| MediaError::Translation("provider cue missing text".into()))?;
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
    let wanted: std::collections::HashSet<u64> = request.cues.iter().map(|(id, _)| *id).collect();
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
        // Prefix tricks must not turn a remote host into "loopback".
        assert!(
            OpenAiCompatibleProvider::new("http://localhost.attacker.example/v1", "m", None)
                .is_err()
        );
        assert!(
            OpenAiCompatibleProvider::new("http://127.0.0.1.attacker.example/v1", "m", None)
                .is_err()
        );
        assert!(OpenAiCompatibleProvider::new("http://[::1]:11434/v1", "m", None).is_ok());
        assert!(OpenAiCompatibleProvider::new("http://LOCALHOST:11434/v1", "m", None).is_ok());
        // Credentials in the URL are refused outright.
        assert!(
            OpenAiCompatibleProvider::new("https://user:pass@api.example.com/v1", "m", None)
                .is_err()
        );
        assert!(OpenAiCompatibleProvider::new("not a url", "m", None).is_err());
    }

    #[test]
    fn is_external_uses_exact_host_not_substring() {
        let external = [
            // Codex regression: localhost as a subdomain label.
            "https://localhost.attacker.example/v1",
            "https://127.0.0.1.attacker.example/v1",
            // localhost only in path/query.
            "https://attacker.example/localhost",
            "https://attacker.example/?next=localhost",
            // Userinfo tricks: real host is after the last '@'.
            "https://localhost@attacker.example/v1",
            "https://127.0.0.1@attacker.example/v1",
            // Lookalike / non-canonical numeric forms.
            "https://localhostx.example/v1",
            "https://2130706433/v1",
            "https://0x7f000001/v1",
            "https://127.1/v1",
            "https://[::2]/v1",
            "https://api.example.com/v1",
            // Unparseable counts as external (safe direction).
            "localhost",
            "",
        ];
        for endpoint in external {
            // Built via pub fields on purpose: is_external must be
            // safe even when `new` validation was bypassed.
            let p = OpenAiCompatibleProvider {
                endpoint: endpoint.into(),
                model: "m".into(),
                api_key_env: None,
            };
            assert!(p.is_external(), "{endpoint} must be external");
        }
        let local = [
            "http://localhost:11434/v1",
            "http://LOCALHOST/v1",
            "http://localhost./v1",
            "http://127.0.0.1:11434/v1",
            "http://127.5.0.9/v1", // whole 127/8 is loopback
            "http://[::1]:11434/v1",
            "http://[0:0:0:0:0:0:0:1]/v1",
            "https://localhost:8443/v1",
        ];
        for endpoint in local {
            let p = OpenAiCompatibleProvider::new(endpoint, "m", None).unwrap();
            assert!(!p.is_external(), "{endpoint} must be local");
        }
    }
}
