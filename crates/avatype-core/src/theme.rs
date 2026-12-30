//! Theme format v1, built-in presets, validation and the on-disk
//! theme store (0.5.2 pure-black theme system).
//!
//! A theme is *data only*: one JSON object, no code, no URLs are
//! ever fetched, unknown fields are rejected, and the serialized
//! form is capped at [`MAX_THEME_BYTES`]. Applying a theme never
//! requires a rebuild; shells read the resolved [`Theme`] roles.
//!
//! ```json
//! {
//!   "schemaVersion": 1,
//!   "id": "warm-paper",
//!   "name": "Warm Paper",
//!   "mode": "light",
//!   "colors": {
//!     "bg": "#FAF6EF", "surface": "#FFFDF8", "surfaceRaised": "#FFFFFF",
//!     "border": "#E3D9C8", "text": "#2B2118", "textMuted": "#5C4B38",
//!     "textFaint": "#7A6A55", "accent": "#B4552D",
//!     "accentStrong": "#96431F", "onAccent": "#FFFFFF",
//!     "focus": "#96431F", "recording": "#0E7C6B", "success": "#2E7D32",
//!     "warning": "#9A6206", "danger": "#B3261E"
//!   },
//!   "radius": { "small": 12, "medium": 16, "large": 20 },
//!   "spacing": { "unit": 4 },
//!   "author": "AvaType",
//!   "description": "Optional free text (never fetched or executed)."
//! }
//! ```
//!
//! Validation rules (see [`Theme::validate`]):
//! - `schemaVersion` must be 1; `id` is a slug (`[a-z0-9-]`, 1–64
//!   chars, no leading/trailing/double hyphen); `name` non-empty.
//! - All 15 color roles present, each `#RRGGBB` (case-insensitive
//!   on input, normalized to uppercase).
//! - WCAG contrast minimums: `text`/`bg`, `text`/`surface`,
//!   `textMuted`/`bg` and `onAccent`/`accent` ≥ 4.5;
//!   `textFaint`/`bg` and `recording`/`bg` ≥ 3.0.
//! - `recording` must stay distinguishable from `accent` and from
//!   `danger`: CIELAB ΔE\*ab ≥ [`MIN_RECORDING_DELTA_E`] (25)
//!   against each, so a custom accent can never make the recording
//!   state look idle or like an error.
//! - `mode` must agree with the palette (dark: `bg` darker than
//!   `text`; light: the reverse) so shells can pick status-bar /
//!   keyboard appearance from `mode` alone.
//! - `radius` values 0–64 with small ≤ medium ≤ large;
//!   `spacing.unit` 2–16.
//!
//! Built-in presets: `pure-black` (default), `soft-dark`, `light`.
//! Shell-level modes `system` / `dynamic` (Android) / `custom` are
//! selection state, not theme files; a theme file is always a
//! concrete `dark` or `light` palette.
//!
//! ## On-disk store (for shells and coordinator docs)
//!
//! [`ThemeStore`] lives under the app data directory:
//! ```text
//! <data_dir>/themes/current.json   selection record (see below)
//! <data_dir>/themes/<id>.json      one validated custom theme per file
//! ```
//! `current.json` is `{"schemaVersion":1,"kind":"preset","id":"pure-black"}`
//! or `{"schemaVersion":1,"kind":"custom","id":"warm-paper"}`. A
//! missing `current.json` means the default preset (`pure-black`).
//! Writes are atomic (unique temp file + fsync + rename); a custom
//! theme is fully validated *before* anything is written, so an
//! invalid import leaves the current theme untouched. Custom ids
//! may not shadow a preset id. Custom files are re-validated on
//! every read, so a hand-edited file that no longer passes is an
//! error, never silently applied.

use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};

use serde::{Deserialize, Serialize};

/// Current (and only) theme JSON schema version.
pub const THEME_SCHEMA_VERSION: u32 = 1;
/// Serialized theme size cap: 64 KiB. Themes are small data files;
/// anything bigger is rejected before parsing.
pub const MAX_THEME_BYTES: usize = 64 * 1024;
/// Minimum CIELAB ΔE\*ab between `recording` and each of `accent`
/// / `danger`. ΔE ≈ 2.3 is just-noticeable; 25 keeps the recording
/// state in a clearly different color category at a glance.
pub const MIN_RECORDING_DELTA_E: f64 = 25.0;
/// Default preset id (pure black).
pub const DEFAULT_PRESET_ID: &str = "pure-black";
/// Built-in preset ids, in display order.
pub const PRESET_IDS: [&str; 3] = ["pure-black", "soft-dark", "light"];
/// Curated accent choices for dark themes (id, `#RRGGBB`). A custom
/// accent hex is allowed wherever a shell offers a picker, subject
/// to the same contrast/recording rules as a full theme.
pub const CURATED_ACCENTS: [(&str, &str); 6] = [
    ("violet", "#A78BFA"),
    ("mint", "#2DD4BF"),
    ("blue", "#60A5FA"),
    ("amber", "#FBBF24"),
    ("rose", "#FB7185"),
    ("white", "#FFFFFF"),
];
/// The 15 required color roles, in contract order.
pub const COLOR_ROLES: [&str; 15] = [
    "bg",
    "surface",
    "surfaceRaised",
    "border",
    "text",
    "textMuted",
    "textFaint",
    "accent",
    "accentStrong",
    "onAccent",
    "focus",
    "recording",
    "success",
    "warning",
    "danger",
];

/// Whether a concrete palette is a dark or light theme.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ThemeMode {
    Dark,
    Light,
}

impl ThemeMode {
    pub fn as_str(self) -> &'static str {
        match self {
            ThemeMode::Dark => "dark",
            ThemeMode::Light => "light",
        }
    }
}

/// The 15 color roles. Values are `#RRGGBB` strings (uppercase
/// after parsing/validation).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct ThemeColors {
    pub bg: String,
    pub surface: String,
    pub surface_raised: String,
    pub border: String,
    pub text: String,
    pub text_muted: String,
    pub text_faint: String,
    pub accent: String,
    pub accent_strong: String,
    pub on_accent: String,
    pub focus: String,
    pub recording: String,
    pub success: String,
    pub warning: String,
    pub danger: String,
}

impl ThemeColors {
    /// Role name → value, in [`COLOR_ROLES`] order.
    pub fn roles(&self) -> [(&'static str, &str); 15] {
        [
            ("bg", &self.bg),
            ("surface", &self.surface),
            ("surfaceRaised", &self.surface_raised),
            ("border", &self.border),
            ("text", &self.text),
            ("textMuted", &self.text_muted),
            ("textFaint", &self.text_faint),
            ("accent", &self.accent),
            ("accentStrong", &self.accent_strong),
            ("onAccent", &self.on_accent),
            ("focus", &self.focus),
            ("recording", &self.recording),
            ("success", &self.success),
            ("warning", &self.warning),
            ("danger", &self.danger),
        ]
    }

    fn normalize(&mut self) {
        for value in [
            &mut self.bg,
            &mut self.surface,
            &mut self.surface_raised,
            &mut self.border,
            &mut self.text,
            &mut self.text_muted,
            &mut self.text_faint,
            &mut self.accent,
            &mut self.accent_strong,
            &mut self.on_accent,
            &mut self.focus,
            &mut self.recording,
            &mut self.success,
            &mut self.warning,
            &mut self.danger,
        ] {
            *value = value.to_ascii_uppercase();
        }
    }
}

/// Corner radii in density-independent pixels.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ThemeRadius {
    pub small: f32,
    pub medium: f32,
    pub large: f32,
}

impl Default for ThemeRadius {
    fn default() -> Self {
        Self {
            small: 12.0,
            medium: 16.0,
            large: 20.0,
        }
    }
}

/// Spacing scale; `unit` is the base step in dp.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ThemeSpacing {
    pub unit: f32,
}

impl Default for ThemeSpacing {
    fn default() -> Self {
        Self { unit: 4.0 }
    }
}

/// One theme (format v1). See module docs for the JSON shape and
/// validation rules.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Theme {
    pub schema_version: u32,
    pub id: String,
    pub name: String,
    pub mode: ThemeMode,
    pub colors: ThemeColors,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub radius: Option<ThemeRadius>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub spacing: Option<ThemeSpacing>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub author: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
}

/// Specific theme validation/store errors. Messages are written for
/// end users and agents fixing a theme file, not just developers.
#[derive(Debug)]
pub enum ThemeError {
    /// Serialized theme exceeds [`MAX_THEME_BYTES`].
    TooLarge {
        bytes: usize,
        max: usize,
    },
    /// Not valid JSON, or not a JSON object.
    InvalidJson(String),
    /// `schemaVersion` missing or not 1.
    UnsupportedSchemaVersion(String),
    /// A required field/role is absent.
    MissingField(String),
    /// A field/role this format does not define.
    UnknownField(String),
    /// `id` is not a valid slug.
    InvalidId(String),
    /// A custom theme tried to use a built-in preset id.
    ReservedId(String),
    /// `name`/`author`/`description` empty, too long, or control chars.
    InvalidText {
        field: &'static str,
        reason: String,
    },
    /// `mode` is not `dark`/`light`, or disagrees with the palette.
    InvalidMode(String),
    /// A color is not `#RRGGBB`.
    InvalidColor {
        role: String,
        value: String,
    },
    /// A required contrast pair is below its minimum.
    ContrastTooLow {
        pair: String,
        ratio: f64,
        minimum: f64,
    },
    /// `recording` is too close to `accent` or `danger`.
    RecordingNotDistinct {
        against: &'static str,
        delta_e: f64,
        minimum: f64,
    },
    /// Radius/spacing out of sane range.
    InvalidMetric(String),
    /// No preset/custom theme with this id.
    NotFound(String),
    /// The on-disk selection record is unreadable/corrupt.
    CorruptStore(String),
    Io(std::io::Error),
}

impl std::fmt::Display for ThemeError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            ThemeError::TooLarge { bytes, max } => {
                write!(f, "theme is {bytes} bytes, over the {max}-byte (64 KiB) limit")
            }
            ThemeError::InvalidJson(m) => write!(f, "theme is not valid JSON: {m}"),
            ThemeError::UnsupportedSchemaVersion(m) => write!(f, "{m}"),
            ThemeError::MissingField(m) => write!(f, "theme is missing {m}"),
            ThemeError::UnknownField(m) => write!(f, "theme has unknown field {m}"),
            ThemeError::InvalidId(m) => write!(f, "{m}"),
            ThemeError::ReservedId(id) => write!(
                f,
                "theme id {id:?} is a built-in preset id; choose a different id for a custom theme"
            ),
            ThemeError::InvalidText { field, reason } => write!(f, "theme {field}: {reason}"),
            ThemeError::InvalidMode(m) => write!(f, "{m}"),
            ThemeError::InvalidColor { role, value } => {
                write!(f, "color role {role} must be #RRGGBB, got {value:?}")
            }
            ThemeError::ContrastTooLow {
                pair,
                ratio,
                minimum,
            } => write!(
                f,
                "contrast of {pair} is {ratio:.2}:1, below the required {minimum:.1}:1"
            ),
            ThemeError::RecordingNotDistinct {
                against,
                delta_e,
                minimum,
            } => write!(
                f,
                "recording color is too close to {against} (ΔE {delta_e:.1}, need at least {minimum:.0}); recording must stay instantly distinguishable"
            ),
            ThemeError::InvalidMetric(m) => write!(f, "{m}"),
            ThemeError::NotFound(m) => write!(f, "{m}"),
            ThemeError::CorruptStore(m) => write!(f, "{m}"),
            ThemeError::Io(e) => write!(f, "io: {e}"),
        }
    }
}
impl std::error::Error for ThemeError {}
impl From<std::io::Error> for ThemeError {
    fn from(e: std::io::Error) -> Self {
        ThemeError::Io(e)
    }
}
impl From<ThemeError> for crate::Error {
    fn from(e: ThemeError) -> Self {
        match e {
            ThemeError::Io(io) => crate::Error::Io(io),
            other => crate::Error::InvalidArgument(other.to_string()),
        }
    }
}

pub type ThemeResult<T> = std::result::Result<T, ThemeError>;

/// Parse `#RRGGBB` into 8-bit channels. `None` for anything else
/// (no `#RGB`, no alpha, no named colors, no `rgb()`).
pub fn parse_hex_color(value: &str) -> Option<(u8, u8, u8)> {
    let hex = value.strip_prefix('#')?;
    if hex.len() != 6 || !hex.bytes().all(|b| b.is_ascii_hexdigit()) {
        return None;
    }
    Some((
        u8::from_str_radix(&hex[0..2], 16).ok()?,
        u8::from_str_radix(&hex[2..4], 16).ok()?,
        u8::from_str_radix(&hex[4..6], 16).ok()?,
    ))
}

fn linear_channel(c: u8) -> f64 {
    let c = c as f64 / 255.0;
    if c <= 0.04045 {
        c / 12.92
    } else {
        ((c + 0.055) / 1.055).powf(2.4)
    }
}

/// WCAG 2.x relative luminance of a `#RRGGBB` color.
pub fn relative_luminance(value: &str) -> Option<f64> {
    let (r, g, b) = parse_hex_color(value)?;
    Some(0.2126 * linear_channel(r) + 0.7152 * linear_channel(g) + 0.0722 * linear_channel(b))
}

/// WCAG contrast ratio (1.0–21.0) between two `#RRGGBB` colors.
pub fn contrast_ratio(a: &str, b: &str) -> Option<f64> {
    let (la, lb) = (relative_luminance(a)?, relative_luminance(b)?);
    let (hi, lo) = if la >= lb { (la, lb) } else { (lb, la) };
    Some((hi + 0.05) / (lo + 0.05))
}

/// CIELAB (D65) coordinates of a `#RRGGBB` color.
fn lab(value: &str) -> Option<(f64, f64, f64)> {
    let (r, g, b) = parse_hex_color(value)?;
    let (r, g, b) = (linear_channel(r), linear_channel(g), linear_channel(b));
    // sRGB -> XYZ (D65), normalized by the D65 white point.
    let x = (0.4124 * r + 0.3576 * g + 0.1805 * b) / 0.95047;
    let y = 0.2126 * r + 0.7152 * g + 0.0722 * b;
    let z = (0.0193 * r + 0.1192 * g + 0.9505 * b) / 1.08883;
    fn f(t: f64) -> f64 {
        if t > 0.008856 {
            t.cbrt()
        } else {
            7.787 * t + 16.0 / 116.0
        }
    }
    let (fx, fy, fz) = (f(x), f(y), f(z));
    Some((116.0 * fy - 16.0, 500.0 * (fx - fy), 200.0 * (fy - fz)))
}

/// CIELAB ΔE\*ab color distance between two `#RRGGBB` colors.
/// 0 = identical; ~2.3 = just noticeable; larger = more distinct.
pub fn color_delta_e(a: &str, b: &str) -> Option<f64> {
    let (la, lb) = (lab(a)?, lab(b)?);
    Some(((la.0 - lb.0).powi(2) + (la.1 - lb.1).powi(2) + (la.2 - lb.2).powi(2)).sqrt())
}

/// One required contrast pair and its measured ratio.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct ContrastCheck {
    pub pair: &'static str,
    pub ratio: f64,
    pub minimum: f64,
    pub pass: bool,
}

fn is_valid_slug(id: &str) -> bool {
    !id.is_empty()
        && id.len() <= 64
        && id.bytes().next().is_some_and(|b| b.is_ascii_alphanumeric())
        && id.bytes().last().is_some_and(|b| b.is_ascii_alphanumeric())
        && !id.contains("--")
        && id
            .bytes()
            .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-')
}

fn check_text(field: &'static str, value: &str, max_chars: usize) -> ThemeResult<()> {
    if value.trim().is_empty() {
        return Err(ThemeError::InvalidText {
            field,
            reason: "must not be empty".into(),
        });
    }
    if value.chars().count() > max_chars {
        return Err(ThemeError::InvalidText {
            field,
            reason: format!("must be at most {max_chars} characters"),
        });
    }
    if value.chars().any(|c| c.is_control()) {
        return Err(ThemeError::InvalidText {
            field,
            reason: "must not contain control characters".into(),
        });
    }
    Ok(())
}

impl Theme {
    /// Effective radius (theme value or the design-system default).
    pub fn radius(&self) -> ThemeRadius {
        self.radius.unwrap_or_default()
    }

    /// Effective spacing (theme value or the design-system default).
    pub fn spacing(&self) -> ThemeSpacing {
        self.spacing.unwrap_or_default()
    }

    /// The six required contrast pairs with measured ratios.
    /// Colors that are not `#RRGGBB` report ratio 0 / pass=false;
    /// [`Theme::validate`] reports those as color errors first.
    pub fn contrast_report(&self) -> Vec<ContrastCheck> {
        let c = &self.colors;
        let pairs: [(&'static str, &str, &str, f64); 6] = [
            ("text/bg", &c.text, &c.bg, 4.5),
            ("text/surface", &c.text, &c.surface, 4.5),
            ("textMuted/bg", &c.text_muted, &c.bg, 4.5),
            ("onAccent/accent", &c.on_accent, &c.accent, 4.5),
            ("textFaint/bg", &c.text_faint, &c.bg, 3.0),
            ("recording/bg", &c.recording, &c.bg, 3.0),
        ];
        pairs
            .into_iter()
            .map(|(pair, fg, bg, minimum)| {
                let ratio = contrast_ratio(fg, bg).unwrap_or(0.0);
                ContrastCheck {
                    pair,
                    ratio,
                    minimum,
                    pass: ratio >= minimum,
                }
            })
            .collect()
    }

    /// Validate every format-v1 rule (module docs). Does not check
    /// the serialized size cap — that is [`parse_theme`]'s job, and
    /// reserved preset ids are only rejected when a theme is
    /// *installed as custom* (exporting a preset must validate).
    pub fn validate(&self) -> ThemeResult<()> {
        if self.schema_version != THEME_SCHEMA_VERSION {
            return Err(ThemeError::UnsupportedSchemaVersion(format!(
                "theme schemaVersion must be {THEME_SCHEMA_VERSION}, got {}",
                self.schema_version
            )));
        }
        if !is_valid_slug(&self.id) {
            return Err(ThemeError::InvalidId(format!(
                "theme id {:?} must be a slug: 1-64 chars of [a-z0-9-], starting and ending with a letter or digit, no double hyphen",
                self.id
            )));
        }
        check_text("name", &self.name, 80)?;
        if let Some(author) = &self.author {
            check_text("author", author, 80)?;
        }
        if let Some(description) = &self.description {
            check_text("description", description, 500)?;
        }
        for (role, value) in self.colors.roles() {
            if parse_hex_color(value).is_none() {
                return Err(ThemeError::InvalidColor {
                    role: role.to_string(),
                    value: value.to_string(),
                });
            }
        }
        // Mode must agree with the palette.
        let bg_lum = relative_luminance(&self.colors.bg).unwrap_or(0.0);
        let text_lum = relative_luminance(&self.colors.text).unwrap_or(0.0);
        match self.mode {
            ThemeMode::Dark if bg_lum >= text_lum => {
                return Err(ThemeError::InvalidMode(
                    "theme mode is \"dark\" but bg is not darker than text".into(),
                ));
            }
            ThemeMode::Light if bg_lum <= text_lum => {
                return Err(ThemeError::InvalidMode(
                    "theme mode is \"light\" but bg is not lighter than text".into(),
                ));
            }
            _ => {}
        }
        for check in self.contrast_report() {
            if !check.pass {
                return Err(ThemeError::ContrastTooLow {
                    pair: check.pair.to_string(),
                    ratio: check.ratio,
                    minimum: check.minimum,
                });
            }
        }
        for (against, other) in [
            ("accent", &self.colors.accent),
            ("danger", &self.colors.danger),
        ] {
            let delta_e = color_delta_e(&self.colors.recording, other).unwrap_or(0.0);
            if delta_e < MIN_RECORDING_DELTA_E {
                return Err(ThemeError::RecordingNotDistinct {
                    against,
                    delta_e,
                    minimum: MIN_RECORDING_DELTA_E,
                });
            }
        }
        if let Some(radius) = self.radius {
            for (field, value) in [
                ("radius.small", radius.small),
                ("radius.medium", radius.medium),
                ("radius.large", radius.large),
            ] {
                if !value.is_finite() || !(0.0..=64.0).contains(&value) {
                    return Err(ThemeError::InvalidMetric(format!(
                        "{field} must be between 0 and 64, got {value}"
                    )));
                }
            }
            if !(radius.small <= radius.medium && radius.medium <= radius.large) {
                return Err(ThemeError::InvalidMetric(
                    "radius must satisfy small <= medium <= large".into(),
                ));
            }
        }
        if let Some(spacing) = self.spacing {
            if !spacing.unit.is_finite() || !(2.0..=16.0).contains(&spacing.unit) {
                return Err(ThemeError::InvalidMetric(format!(
                    "spacing.unit must be between 2 and 16, got {}",
                    spacing.unit
                )));
            }
        }
        Ok(())
    }

    /// Canonical pretty JSON (the export form). Colors are already
    /// normalized to uppercase by parsing/presets.
    pub fn to_json(&self) -> String {
        serde_json::to_string_pretty(self).unwrap_or_default()
    }
}

/// Parse and validate a theme from raw bytes (file, import, MCP
/// argument re-serialized). Enforces the 64 KiB cap before parsing
/// and reports missing/unknown fields by name. Data only: nothing
/// in the theme is executed or fetched.
pub fn parse_theme(bytes: &[u8]) -> ThemeResult<Theme> {
    if bytes.len() > MAX_THEME_BYTES {
        return Err(ThemeError::TooLarge {
            bytes: bytes.len(),
            max: MAX_THEME_BYTES,
        });
    }
    let value: serde_json::Value =
        serde_json::from_slice(bytes).map_err(|e| ThemeError::InvalidJson(e.to_string()))?;
    let obj = value
        .as_object()
        .ok_or_else(|| ThemeError::InvalidJson("top level must be a JSON object".into()))?;
    const FIELDS: [&str; 9] = [
        "schemaVersion",
        "id",
        "name",
        "mode",
        "colors",
        "radius",
        "spacing",
        "author",
        "description",
    ];
    for key in obj.keys() {
        if !FIELDS.contains(&key.as_str()) {
            return Err(ThemeError::UnknownField(format!(
                "{key:?} (allowed: {})",
                FIELDS.join(", ")
            )));
        }
    }
    match obj.get("schemaVersion") {
        None => return Err(ThemeError::MissingField("\"schemaVersion\"".into())),
        Some(v) if v.as_u64() != Some(THEME_SCHEMA_VERSION as u64) => {
            return Err(ThemeError::UnsupportedSchemaVersion(format!(
                "theme schemaVersion must be {THEME_SCHEMA_VERSION}, got {v}"
            )));
        }
        _ => {}
    }
    for field in ["id", "name", "mode", "colors"] {
        if !obj.contains_key(field) {
            return Err(ThemeError::MissingField(format!("\"{field}\"")));
        }
    }
    if let Some(mode) = obj.get("mode").and_then(|v| v.as_str()) {
        if mode != "dark" && mode != "light" {
            return Err(ThemeError::InvalidMode(format!(
                "theme mode must be \"dark\" or \"light\", got {mode:?} (system/dynamic/custom are shell selection states, not theme files)"
            )));
        }
    }
    let colors = obj
        .get("colors")
        .and_then(|v| v.as_object())
        .ok_or_else(|| ThemeError::InvalidJson("\"colors\" must be an object".into()))?;
    for key in colors.keys() {
        if !COLOR_ROLES.contains(&key.as_str()) {
            return Err(ThemeError::UnknownField(format!(
                "color role {key:?} (allowed: {})",
                COLOR_ROLES.join(", ")
            )));
        }
    }
    for role in COLOR_ROLES {
        match colors.get(role) {
            None => return Err(ThemeError::MissingField(format!("color role \"{role}\""))),
            Some(v) if !v.is_string() => {
                return Err(ThemeError::InvalidColor {
                    role: role.to_string(),
                    value: v.to_string(),
                });
            }
            _ => {}
        }
    }
    let mut theme: Theme =
        serde_json::from_value(value).map_err(|e| ThemeError::InvalidJson(e.to_string()))?;
    theme.colors.normalize();
    theme.validate()?;
    Ok(theme)
}

/// [`parse_theme`] for string input (MCP arguments, tests).
pub fn parse_theme_str(text: &str) -> ThemeResult<Theme> {
    parse_theme(text.as_bytes())
}

fn preset_theme(
    id: &str,
    name: &str,
    mode: ThemeMode,
    description: &str,
    colors: [&str; 15],
) -> Theme {
    let c = |i: usize| colors[i].to_string();
    Theme {
        schema_version: THEME_SCHEMA_VERSION,
        id: id.to_string(),
        name: name.to_string(),
        mode,
        colors: ThemeColors {
            bg: c(0),
            surface: c(1),
            surface_raised: c(2),
            border: c(3),
            text: c(4),
            text_muted: c(5),
            text_faint: c(6),
            accent: c(7),
            accent_strong: c(8),
            on_accent: c(9),
            focus: c(10),
            recording: c(11),
            success: c(12),
            warning: c(13),
            danger: c(14),
        },
        radius: Some(ThemeRadius::default()),
        spacing: Some(ThemeSpacing::default()),
        author: Some("AvaType".to_string()),
        description: Some(description.to_string()),
    }
}

/// All built-in presets, in display order. Palettes are the 0.5.2
/// shared contract (pure black default; purple is a small accent,
/// never a gradient background).
pub fn presets() -> Vec<Theme> {
    vec![
        preset_theme(
            "pure-black",
            "Pure Black",
            ThemeMode::Dark,
            "Default. True-black background, white text, violet accent.",
            [
                "#000000", "#0A0A0A", "#141414", "#262626", "#FFFFFF", "#B8B8B8", "#8A8A8A",
                "#A78BFA", "#C4B5FD", "#140A2E", "#C4B5FD", "#2DD4BF", "#34D399", "#FBBF24",
                "#F87171",
            ],
        ),
        preset_theme(
            "soft-dark",
            "Soft Dark",
            ThemeMode::Dark,
            "Night theme with lower glare than pure black.",
            [
                "#121212", "#1B1B1B", "#242424", "#333333", "#F2F2F2", "#C4C4C4", "#9A9A9A",
                "#A78BFA", "#C4B5FD", "#140A2E", "#C4B5FD", "#2DD4BF", "#34D399", "#FBBF24",
                "#F87171",
            ],
        ),
        preset_theme(
            "light",
            "Light",
            ThemeMode::Light,
            "Day theme on near-white.",
            [
                "#FAFAFA", "#FFFFFF", "#FFFFFF", "#D9D9D9", "#111111", "#444444", "#666666",
                "#6D4AC8", "#55339E", "#FFFFFF", "#55339E", "#0F766E", "#047857", "#92400E",
                "#B91C1C",
            ],
        ),
    ]
}

/// One built-in preset by id.
pub fn preset(id: &str) -> Option<Theme> {
    presets().into_iter().find(|t| t.id == id)
}

/// Whether `id` is a built-in preset id (reserved for customs).
pub fn is_preset_id(id: &str) -> bool {
    PRESET_IDS.contains(&id)
}

/// The persisted theme selection (`themes/current.json`).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct ThemeSelection {
    pub schema_version: u32,
    /// `"preset"` or `"custom"`.
    pub kind: String,
    pub id: String,
}

impl Default for ThemeSelection {
    fn default() -> Self {
        Self {
            schema_version: THEME_SCHEMA_VERSION,
            kind: "preset".to_string(),
            id: DEFAULT_PRESET_ID.to_string(),
        }
    }
}

impl ThemeSelection {
    pub fn is_preset(&self) -> bool {
        self.kind == "preset"
    }
}

/// One installed custom theme file and whether it still validates.
#[derive(Debug)]
pub struct InstalledTheme {
    /// File stem (the id the file was installed under).
    pub id: String,
    pub path: PathBuf,
    pub theme: ThemeResult<Theme>,
}

/// On-disk theme store under `<data_dir>/themes/` (module docs).
/// Shared by the agent CLI/MCP and available to shells.
pub struct ThemeStore {
    dir: PathBuf,
}

fn atomic_write(path: &Path, bytes: &[u8]) -> ThemeResult<()> {
    use std::io::Write;
    let dir = path.parent().unwrap_or(Path::new("."));
    std::fs::create_dir_all(dir)?;
    static COUNTER: AtomicU64 = AtomicU64::new(0);
    let tmp = dir.join(format!(
        ".{}.tmp-{}-{}",
        path.file_name().unwrap_or_default().to_string_lossy(),
        std::process::id(),
        COUNTER.fetch_add(1, Ordering::Relaxed)
    ));
    let write_tmp = (|| -> ThemeResult<()> {
        let mut f = std::fs::OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(&tmp)?;
        f.write_all(bytes)?;
        f.sync_all()?;
        Ok(())
    })();
    if let Err(e) = write_tmp {
        let _ = std::fs::remove_file(&tmp);
        return Err(e);
    }
    if let Err(e) = std::fs::rename(&tmp, path) {
        let _ = std::fs::remove_file(&tmp);
        return Err(e.into());
    }
    #[cfg(unix)]
    if let Ok(d) = std::fs::File::open(dir) {
        let _ = d.sync_all();
    }
    Ok(())
}

impl ThemeStore {
    /// Store rooted at an app data directory; themes live in its
    /// `themes/` subdirectory.
    pub fn new(data_dir: PathBuf) -> Self {
        Self {
            dir: data_dir.join("themes"),
        }
    }

    /// The `themes/` directory itself.
    pub fn dir(&self) -> &Path {
        &self.dir
    }

    fn selection_path(&self) -> PathBuf {
        self.dir.join("current.json")
    }

    fn custom_path(&self, id: &str) -> PathBuf {
        // Callers only pass validated slugs, so this cannot escape
        // the themes directory.
        self.dir.join(format!("{id}.json"))
    }

    /// Current selection; the default preset when nothing was ever
    /// applied. A corrupt selection record is an error (shells may
    /// fall back to the default preset on error).
    pub fn current_selection(&self) -> ThemeResult<ThemeSelection> {
        let raw = match std::fs::read(self.selection_path()) {
            Ok(raw) => raw,
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => {
                return Ok(ThemeSelection::default())
            }
            Err(e) => return Err(e.into()),
        };
        if raw.len() > MAX_THEME_BYTES {
            return Err(ThemeError::CorruptStore(format!(
                "theme selection {} is implausibly large",
                self.selection_path().display()
            )));
        }
        let selection: ThemeSelection = serde_json::from_slice(&raw).map_err(|e| {
            ThemeError::CorruptStore(format!(
                "theme selection {} is corrupt: {e}",
                self.selection_path().display()
            ))
        })?;
        if selection.schema_version != THEME_SCHEMA_VERSION
            || !matches!(selection.kind.as_str(), "preset" | "custom")
            || !is_valid_slug(&selection.id)
        {
            return Err(ThemeError::CorruptStore(format!(
                "theme selection {} has an invalid record: {selection:?}",
                self.selection_path().display()
            )));
        }
        Ok(selection)
    }

    /// Resolve the current selection to a concrete, validated theme.
    pub fn current_theme(&self) -> ThemeResult<Theme> {
        let selection = self.current_selection()?;
        if selection.is_preset() {
            preset(&selection.id).ok_or_else(|| {
                ThemeError::CorruptStore(format!(
                    "selected preset {:?} does not exist",
                    selection.id
                ))
            })
        } else {
            self.installed_theme(&selection.id)
        }
    }

    /// Load and re-validate one installed custom theme by id.
    pub fn installed_theme(&self, id: &str) -> ThemeResult<Theme> {
        if !is_valid_slug(id) {
            return Err(ThemeError::InvalidId(format!(
                "theme id {id:?} is not a valid slug"
            )));
        }
        let path = self.custom_path(id);
        let raw = std::fs::read(&path).map_err(|e| {
            if e.kind() == std::io::ErrorKind::NotFound {
                ThemeError::NotFound(format!(
                    "no installed custom theme {id:?} (looked in {})",
                    path.display()
                ))
            } else {
                ThemeError::Io(e)
            }
        })?;
        let theme = parse_theme(&raw)?;
        if theme.id != id {
            return Err(ThemeError::CorruptStore(format!(
                "installed theme file {} declares id {:?}, expected {id:?}",
                path.display(),
                theme.id
            )));
        }
        Ok(theme)
    }

    /// Installed custom themes, sorted by id. Files that no longer
    /// validate are reported with their error instead of hidden.
    pub fn list_custom(&self) -> Vec<InstalledTheme> {
        let mut out = Vec::new();
        let entries = match std::fs::read_dir(&self.dir) {
            Ok(entries) => entries,
            Err(_) => return out,
        };
        for entry in entries.flatten() {
            let path = entry.path();
            if path.extension().and_then(|e| e.to_str()) != Some("json") {
                continue;
            }
            let Some(stem) = path.file_stem().and_then(|s| s.to_str()) else {
                continue;
            };
            if stem == "current" || stem.starts_with('.') {
                continue;
            }
            let id = stem.to_string();
            let theme = self.installed_theme(&id);
            out.push(InstalledTheme { id, path, theme });
        }
        out.sort_by(|a, b| a.id.cmp(&b.id));
        out
    }

    fn write_selection(&self, kind: &str, id: &str) -> ThemeResult<ThemeSelection> {
        let selection = ThemeSelection {
            schema_version: THEME_SCHEMA_VERSION,
            kind: kind.to_string(),
            id: id.to_string(),
        };
        let raw = serde_json::to_string_pretty(&selection)
            .map_err(|e| ThemeError::InvalidJson(e.to_string()))?;
        atomic_write(&self.selection_path(), raw.as_bytes())?;
        Ok(selection)
    }

    /// Apply a built-in preset by id.
    pub fn apply_preset(&self, id: &str) -> ThemeResult<Theme> {
        let theme = preset(id).ok_or_else(|| {
            ThemeError::NotFound(format!(
                "unknown preset {id:?} (presets: {})",
                PRESET_IDS.join(", ")
            ))
        })?;
        self.write_selection("preset", id)?;
        Ok(theme)
    }

    /// Install (or replace) a custom theme and apply it. The theme
    /// is fully validated before anything is written, so a rejected
    /// theme leaves the current selection and files untouched.
    pub fn apply_custom(&self, theme: &Theme) -> ThemeResult<Theme> {
        theme.validate()?;
        if is_preset_id(&theme.id) {
            return Err(ThemeError::ReservedId(theme.id.clone()));
        }
        let mut theme = theme.clone();
        theme.colors.normalize();
        atomic_write(&self.custom_path(&theme.id), theme.to_json().as_bytes())?;
        self.write_selection("custom", &theme.id)?;
        Ok(theme)
    }

    /// Parse raw theme bytes and apply as a custom theme. Invalid
    /// input changes nothing on disk.
    pub fn import_and_apply(&self, bytes: &[u8]) -> ThemeResult<Theme> {
        let theme = parse_theme(bytes)?;
        self.apply_custom(&theme)
    }

    /// Apply an already-installed custom theme by id.
    pub fn apply_installed(&self, id: &str) -> ThemeResult<Theme> {
        let theme = self.installed_theme(id)?;
        self.write_selection("custom", id)?;
        Ok(theme)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn valid_custom() -> Theme {
        let mut theme = preset("pure-black").unwrap();
        theme.id = "my-theme".into();
        theme.name = "My Theme".into();
        theme
    }

    fn test_store(tag: &str) -> (PathBuf, ThemeStore) {
        static N: AtomicU64 = AtomicU64::new(0);
        let dir = std::env::temp_dir().join(format!(
            "avatype-theme-{tag}-{}-{}",
            std::process::id(),
            N.fetch_add(1, Ordering::Relaxed)
        ));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let store = ThemeStore::new(dir.clone());
        (dir, store)
    }

    #[test]
    fn presets_match_contract_and_pass_validation() {
        let expected: [(&str, [&str; 15]); 3] = [
            (
                "pure-black",
                [
                    "#000000", "#0A0A0A", "#141414", "#262626", "#FFFFFF", "#B8B8B8", "#8A8A8A",
                    "#A78BFA", "#C4B5FD", "#140A2E", "#C4B5FD", "#2DD4BF", "#34D399", "#FBBF24",
                    "#F87171",
                ],
            ),
            (
                "soft-dark",
                [
                    "#121212", "#1B1B1B", "#242424", "#333333", "#F2F2F2", "#C4C4C4", "#9A9A9A",
                    "#A78BFA", "#C4B5FD", "#140A2E", "#C4B5FD", "#2DD4BF", "#34D399", "#FBBF24",
                    "#F87171",
                ],
            ),
            (
                "light",
                [
                    "#FAFAFA", "#FFFFFF", "#FFFFFF", "#D9D9D9", "#111111", "#444444", "#666666",
                    "#6D4AC8", "#55339E", "#FFFFFF", "#55339E", "#0F766E", "#047857", "#92400E",
                    "#B91C1C",
                ],
            ),
        ];
        assert_eq!(presets().len(), 3);
        for (id, colors) in expected {
            let theme = preset(id).unwrap();
            for ((role, value), want) in theme.colors.roles().into_iter().zip(colors) {
                assert_eq!(value, want, "{id} role {role}");
            }
            theme.validate().unwrap();
            // Round-trip through the JSON format.
            assert_eq!(parse_theme_str(&theme.to_json()).unwrap(), theme);
            for check in theme.contrast_report() {
                assert!(check.pass, "{id} {} = {:.2}", check.pair, check.ratio);
            }
        }
        assert_eq!(preset(DEFAULT_PRESET_ID).unwrap().colors.bg, "#000000");
        assert!(preset("system").is_none());
        for (_, hex) in CURATED_ACCENTS {
            assert!(parse_hex_color(hex).is_some());
        }
    }

    #[test]
    fn contrast_ratio_known_values() {
        assert!((contrast_ratio("#000000", "#FFFFFF").unwrap() - 21.0).abs() < 0.01);
        assert!((contrast_ratio("#FFFFFF", "#FFFFFF").unwrap() - 1.0).abs() < 0.001);
        // Order does not matter.
        assert_eq!(
            contrast_ratio("#123456", "#FEDCBA"),
            contrast_ratio("#FEDCBA", "#123456")
        );
        assert!(contrast_ratio("red", "#FFFFFF").is_none());
        assert!(contrast_ratio("#FFF", "#FFFFFF").is_none());
    }

    #[test]
    fn recording_distinctness_rule() {
        // Preset recording vs accent/danger is far apart.
        assert!(color_delta_e("#2DD4BF", "#A78BFA").unwrap() >= MIN_RECORDING_DELTA_E);
        assert!(color_delta_e("#2DD4BF", "#F87171").unwrap() >= MIN_RECORDING_DELTA_E);
        // Identical or near-identical colors fail.
        assert_eq!(color_delta_e("#2DD4BF", "#2DD4BF").unwrap(), 0.0);
        let mut theme = valid_custom();
        theme.colors.accent = theme.colors.recording.clone(); // mint accent
        assert!(matches!(
            theme.validate(),
            Err(ThemeError::RecordingNotDistinct {
                against: "accent",
                ..
            })
        ));
        let mut theme = valid_custom();
        theme.colors.danger = "#FB7185".into();
        theme.colors.recording = "#F87171".into();
        assert!(matches!(
            theme.validate(),
            Err(ThemeError::RecordingNotDistinct {
                against: "danger",
                ..
            })
        ));
    }

    #[test]
    fn invalid_themes_fail_with_specific_errors() {
        let base = valid_custom().to_json();
        let mutate = |f: &dyn Fn(&mut serde_json::Value)| -> ThemeError {
            let mut v: serde_json::Value = serde_json::from_str(&base).unwrap();
            f(&mut v);
            parse_theme_str(&v.to_string()).unwrap_err()
        };
        assert!(matches!(
            mutate(&|v| v["schemaVersion"] = 2.into()),
            ThemeError::UnsupportedSchemaVersion(_)
        ));
        assert!(matches!(
            mutate(&|v| {
                v.as_object_mut().unwrap().remove("schemaVersion");
            }),
            ThemeError::MissingField(_)
        ));
        assert!(matches!(
            mutate(&|v| v["id"] = "Bad Id!".into()),
            ThemeError::InvalidId(_)
        ));
        assert!(matches!(
            mutate(&|v| v["id"] = "-leading".into()),
            ThemeError::InvalidId(_)
        ));
        assert!(matches!(
            mutate(&|v| v["name"] = "  ".into()),
            ThemeError::InvalidText { field: "name", .. }
        ));
        assert!(matches!(
            mutate(&|v| v["mode"] = "system".into()),
            ThemeError::InvalidMode(_)
        ));
        assert!(matches!(
            mutate(&|v| v["mode"] = "light".into()),
            ThemeError::InvalidMode(_)
        ));
        assert!(matches!(
            mutate(&|v| {
                v["colors"].as_object_mut().unwrap().remove("recording");
            }),
            ThemeError::MissingField(_)
        ));
        assert!(matches!(
            mutate(&|v| v["colors"]["glow"] = "#FF00FF".into()),
            ThemeError::UnknownField(_)
        ));
        assert!(matches!(
            mutate(&|v| v["script"] = "evil()".into()),
            ThemeError::UnknownField(_)
        ));
        assert!(matches!(
            mutate(&|v| v["colors"]["bg"] = "black".into()),
            ThemeError::InvalidColor { .. }
        ));
        assert!(matches!(
            mutate(&|v| v["colors"]["bg"] = "#000".into()),
            ThemeError::InvalidColor { .. }
        ));
        assert!(matches!(
            mutate(&|v| v["colors"]["textMuted"] = "#333333".into()),
            ThemeError::ContrastTooLow { .. }
        ));
        assert!(matches!(
            mutate(&|v| v["colors"]["onAccent"] = "#A78BFA".into()),
            ThemeError::ContrastTooLow { .. }
        ));
        assert!(matches!(
            mutate(&|v| v["radius"] = serde_json::json!({"small": 99, "medium": 16, "large": 20})),
            ThemeError::InvalidMetric(_)
        ));
        assert!(matches!(
            mutate(&|v| v["radius"] = serde_json::json!({"small": 20, "medium": 16, "large": 12})),
            ThemeError::InvalidMetric(_)
        ));
        assert!(matches!(
            mutate(&|v| v["spacing"] = serde_json::json!({"unit": 100})),
            ThemeError::InvalidMetric(_)
        ));
        assert!(matches!(
            parse_theme_str("{not json").unwrap_err(),
            ThemeError::InvalidJson(_)
        ));
        assert!(matches!(
            parse_theme_str("[]").unwrap_err(),
            ThemeError::InvalidJson(_)
        ));
        let big = vec![b' '; MAX_THEME_BYTES + 1];
        assert!(matches!(
            parse_theme(&big).unwrap_err(),
            ThemeError::TooLarge { .. }
        ));
    }

    #[test]
    fn lowercase_hex_normalized_and_optional_fields() {
        let mut v: serde_json::Value = serde_json::from_str(&valid_custom().to_json()).unwrap();
        v["colors"]["bg"] = "#0a0a0a".into();
        v.as_object_mut().unwrap().remove("radius");
        v.as_object_mut().unwrap().remove("spacing");
        v.as_object_mut().unwrap().remove("author");
        v.as_object_mut().unwrap().remove("description");
        let theme = parse_theme_str(&v.to_string()).unwrap();
        assert_eq!(theme.colors.bg, "#0A0A0A");
        assert_eq!(theme.radius(), ThemeRadius::default());
        assert_eq!(theme.spacing(), ThemeSpacing::default());
    }

    #[test]
    fn store_apply_list_and_invalid_import_keeps_current() {
        let (dir, store) = test_store("apply");
        // Default: pure-black preset, nothing on disk yet.
        assert_eq!(
            store.current_selection().unwrap(),
            ThemeSelection::default()
        );
        assert_eq!(store.current_theme().unwrap().id, "pure-black");
        assert!(store.list_custom().is_empty());

        store.apply_preset("soft-dark").unwrap();
        assert_eq!(store.current_theme().unwrap().id, "soft-dark");

        let custom = valid_custom();
        store.apply_custom(&custom).unwrap();
        assert_eq!(store.current_theme().unwrap(), custom);
        let listed = store.list_custom();
        assert_eq!(listed.len(), 1);
        assert_eq!(listed[0].id, "my-theme");
        assert!(listed[0].theme.is_ok());

        // Invalid import: current selection and files untouched.
        let before = std::fs::read_to_string(dir.join("themes/current.json")).unwrap();
        assert!(store.import_and_apply(b"{\"schemaVersion\":1}").is_err());
        let mut bad = valid_custom();
        bad.colors.text = "#111111".into(); // contrast vs black bg
        assert!(store.apply_custom(&bad).is_err());
        assert_eq!(
            std::fs::read_to_string(dir.join("themes/current.json")).unwrap(),
            before
        );
        assert_eq!(store.current_theme().unwrap().id, "my-theme");

        // Preset ids are reserved for customs.
        let shadow = preset("light").unwrap();
        assert!(matches!(
            store.apply_custom(&shadow),
            Err(ThemeError::ReservedId(_))
        ));

        // Re-apply installed custom after switching away.
        store.apply_preset("light").unwrap();
        store.apply_installed("my-theme").unwrap();
        assert_eq!(store.current_theme().unwrap().id, "my-theme");
        assert!(store.apply_preset("nope").is_err());
        assert!(store.apply_installed("../escape").is_err());
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn store_corrupt_files_are_errors_not_silent_defaults() {
        let (dir, store) = test_store("corrupt");
        std::fs::create_dir_all(dir.join("themes")).unwrap();
        std::fs::write(dir.join("themes/current.json"), "{broken").unwrap();
        assert!(matches!(
            store.current_selection(),
            Err(ThemeError::CorruptStore(_))
        ));
        // A hand-broken custom file is listed with its error.
        std::fs::write(dir.join("themes/broken.json"), "{}").unwrap();
        let listed = store.list_custom();
        assert_eq!(listed.len(), 1);
        assert!(listed[0].theme.is_err());
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn brand_example_themes_all_validate() {
        // brand/themes/*.json ship as proof of the format; every
        // file there must pass the real validator.
        let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../brand/themes");
        let mut count = 0;
        for entry in std::fs::read_dir(&dir).expect("brand/themes must exist") {
            let path = entry.unwrap().path();
            if path.extension().and_then(|e| e.to_str()) != Some("json") {
                continue;
            }
            let raw = std::fs::read(&path).unwrap();
            let theme = parse_theme(&raw)
                .unwrap_or_else(|e| panic!("{} must validate: {e}", path.display()));
            assert!(
                !is_preset_id(&theme.id),
                "example {} must not shadow a preset",
                path.display()
            );
            count += 1;
        }
        assert!(
            count >= 2,
            "expected at least 2 example themes, got {count}"
        );
    }
}
