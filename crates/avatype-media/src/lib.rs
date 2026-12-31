//! AvaType media layer (0.3.0): media engine, subtitle engine,
//! translation abstraction, job system and the shared service layer
//! used by the CLI, desktop Media Studio and the MCP server.
//!
//! Design rules inherited from the core: offline-first, no account, no
//! telemetry, no API key required for local functionality. Translation
//! providers and the MCP server are optional and disabled by default.
//! FFmpeg is an external system tool, never bundled or linked.

pub mod error;
pub mod jobs;
pub mod media;
pub mod pipeline;
pub mod service;
pub mod subtitles;
pub mod translation;

pub use error::{MediaError, Result};
pub use service::{AvaTypeService, PipelineRequest, ServiceConfig};
