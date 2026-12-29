//! Integration tests with rights-clean generated media (ffmpeg lavfi
//! tones/color). Skipped gracefully when system FFmpeg is absent —
//! that is the supported configuration, not a failure.

use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::atomic::AtomicBool;
use std::time::Duration;

use avatype_media::media::{self, MediaTools};
use avatype_media::subtitles::{self, ExportOptions, Profile, SubtitleFormat, TimedWord};
use avatype_media::translation::{translate_document, MockProvider, TranslateOptions};

fn tmpdir(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!(
        "avatype-media-it-{name}-{}-{}",
        std::process::id(),
        avatype_media::jobs::now_ms()
    ));
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

fn ffmpeg_available() -> Option<MediaTools> {
    MediaTools::discover().ok()
}

fn run_ffmpeg(tools: &MediaTools, args: &[&str]) {
    let status = Command::new(&tools.ffmpeg)
        .args(args)
        .status()
        .expect("spawn ffmpeg");
    assert!(status.success(), "ffmpeg {args:?} failed");
}

#[test]
fn inspect_extract_mux_multi_track() {
    let Some(tools) = ffmpeg_available() else {
        eprintln!("skipping: system FFmpeg not installed (supported configuration)");
        return;
    };
    let dir = tmpdir("multi");
    let input = dir.join("multi.mp4");
    // Video + two audio tracks (440Hz en, 660Hz fa), generated media.
    run_ffmpeg(
        &tools,
        &[
            "-hide_banner",
            "-loglevel",
            "error",
            "-y",
            "-f",
            "lavfi",
            "-i",
            "color=c=black:s=160x120:r=10:d=2",
            "-f",
            "lavfi",
            "-i",
            "sine=frequency=440:d=2",
            "-f",
            "lavfi",
            "-i",
            "sine=frequency=660:d=2",
            "-map",
            "0:v",
            "-map",
            "1:a",
            "-map",
            "2:a",
            "-c:v",
            "mpeg4",
            "-c:a",
            "aac",
            "-metadata:s:a:0",
            "language=eng",
            "-metadata:s:a:1",
            "language=fas",
            input.to_str().unwrap(),
        ],
    );
    let info = media::inspect(&tools, &input, &AtomicBool::new(false)).unwrap();
    assert!(info.has_video());
    assert_eq!(info.audio_tracks().len(), 2);
    assert_eq!(info.audio_tracks()[1].language.as_deref(), Some("fas"));

    // Extract the second track specifically.
    let wav = dir.join("track2.wav");
    media::extract_audio_16k(
        &tools,
        &input,
        Some(info.audio_tracks()[1].index),
        &wav,
        Duration::from_secs(60),
        &AtomicBool::new(false),
    )
    .unwrap();
    let bytes = std::fs::read(&wav).unwrap();
    let (mono, rate) = avatype_core::audio::read_wav(&bytes).unwrap();
    assert_eq!(rate, 16_000);
    assert!(mono.len() > 16_000);

    // Subtitle generation + mock translation + bilingual export + mux.
    let words: Vec<TimedWord> = vec![
        TimedWord {
            text: "سلام".into(),
            start_ms: 0,
            end_ms: 500,
            join: false,
        },
        TimedWord {
            text: "دنیا.".into(),
            start_ms: 550,
            end_ms: 1000,
            join: false,
        },
        TimedWord {
            text: "Hello".into(),
            start_ms: 1500,
            end_ms: 1900,
            join: false,
        },
        TimedWord {
            text: "world.".into(),
            start_ms: 1950,
            end_ms: 2400,
            join: false,
        },
    ];
    let cues = subtitles::segment(&words, &Profile::Movie.config());
    let doc = avatype_media::subtitles::SubtitleDocument {
        language: "fa".into(),
        translated_language: None,
        cues,
    };
    let translated = translate_document(
        &MockProvider,
        &doc,
        "en",
        &TranslateOptions::default(),
        &AtomicBool::new(false),
        &mut |_, _| {},
    )
    .unwrap();
    let srt = subtitles::export(
        &translated,
        SubtitleFormat::Srt,
        &ExportOptions {
            bilingual: true,
            ..Default::default()
        },
    )
    .unwrap();
    let srt_path = dir.join("subs.srt");
    std::fs::write(&srt_path, &srt).unwrap();
    let parsed = subtitles::parse(&srt, SubtitleFormat::Srt, "fa").unwrap();
    assert_eq!(parsed.cues.len(), doc.cues.len());

    let muxed = dir.join("muxed.mp4");
    media::mux_subtitles(
        &tools,
        &input,
        &srt_path,
        &muxed,
        "fa",
        Duration::from_secs(60),
        &AtomicBool::new(false),
    )
    .unwrap();
    let muxed_info = media::inspect(&tools, &muxed, &AtomicBool::new(false)).unwrap();
    assert!(
        muxed_info
            .streams
            .iter()
            .any(|s| s.kind == media::StreamKind::Subtitle),
        "muxed file must carry a subtitle stream: {:?}",
        muxed_info.streams
    );
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn malformed_media_is_typed_error() {
    let Some(tools) = ffmpeg_available() else {
        return;
    };
    let dir = tmpdir("bad");
    let bad = dir.join("bad.mp4");
    std::fs::write(&bad, b"this is not media at all").unwrap();
    let err = media::inspect(&tools, &bad, &AtomicBool::new(false)).unwrap_err();
    assert_eq!(err.kind(), "probe_failed");
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn missing_ffmpeg_is_typed_with_install_instructions() {
    let tools = MediaTools::from_paths(
        PathBuf::from("/nonexistent/ffmpeg"),
        PathBuf::from("/nonexistent/ffprobe"),
    );
    let err = tools.require_version().unwrap_err();
    assert_eq!(err.kind(), "ffmpeg_missing");
    assert!(err.to_string().contains("pacman"));
    assert!(err.to_string().contains("winget"));
    let _ = Path::new("");
}
