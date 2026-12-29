# Marketing assets (0.4.0)

Screenshots in `screenshots/` and the promo video in `video/` show the
**real AvaType 0.4.0 desktop frontend** in its built-in demo mode
(`?demo=studio|media|history|models|dictionary|settings|onboarding`,
plus `state`, `lang` and `theme` parameters; Mini Studio via
`?window=mini&demo=1&state=recording`). In demo mode no Tauri/backend
command runs and the UI shows a visible "Demo data" badge and banner —
the transcripts, history, model list and media file are sample data
(model-pack sizes in demo mode are the real pinned-manifest totals).

Honesty labels:

- Rendered on the build host (قندعلی's host) with WebKitGTK 2.52.6 —
  the same engine Tauri uses on Linux — under Xvfb, from the
  production frontend build (`npm run build` in `apps/desktop`)
  served locally. Not screenshots from a phone, and not mockups.
- Main windows: 1600×1000 px at 1.25 zoom (1280×800 CSS viewport);
  Media Studio 1600×1400, Models 1600×1150, Settings 1600×1250;
  Mini Studio 650×450. PNGs losslessly optimized.
- `video/avatype-0.4.0-promo.mp4`: 22.1 s, 1920×1080, H.264, 30 fps,
  **silent** (no audio track, so no licensing question), ~1.5 MB.
  It is a crossfaded sequence of the screenshots above with
  Persian + English captions and the voiceprint logo
  (`brand/png/logo-primary-512.png`) intro/outro, assembled with the
  system FFmpeg (not bundled with the app). `video/poster.png` is its
  intro frame.
- AvaType 0.4.0 is unreleased and has not been physically tested on
  the maintainer's devices; nothing here claims otherwise.

Regenerate: build the frontend, serve `apps/desktop/dist` locally,
open the demo URLs above in any browser/WebKit view at the sizes
listed, and screenshot. Keep the demo badge visible — it is the
honesty label, not decoration to crop out.
