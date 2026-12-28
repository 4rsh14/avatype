# AvaType Improvement Roadmap — after 0.2.2 hardening

Ordered by risk reduction, not feature appeal. Reliability first.

## Next milestone (recommended): physical-device validation

1. Arshia runs `DEVICE_TESTING.md` Android A1–A15 on the signed
   0.2.2 APK (uninstall debug/other-signature build first) and
   Linux L1–L6 insertion matrix. Fix what reality breaks.
2. Add the four `ANDROID_*` GitHub secrets so CI signs releases
   directly and the unsigned-handoff branch dance disappears.
3. Decide ydotool: remove, or keep as explicit opt-in with
   AGENTS.md/docs amended (uinput injection vs Wayland rule).
   Until decided: behaviour frozen, not expanded.

## Then: measurement before tuning

4. Run `benchmarks/` harness on licensed data (FLEURS fa/en first,
   then top packs): WER/CER/RTF/latency per language, published
   with dataset + normalization stated. Calibrate the LID
   confidence threshold from that data. Accent/noise sets (A22).
5. Streaming latency + resampler CPU measurement; perf-regression
   CI only once numbers are stable enough not to flake (A33).

## Product (after the above)

6. Cancel buttons in Android/iOS download UI (native cancel
   already works); model-manager page: free space, last integrity
   check, delete pack (A27).
7. History retention setting + optional encryption (A28);
   unified diagnostics page (A29).
8. Undo last insertion only with a focus/target verification
   story (A30) — blind backspaces are a data-loss feature.
9. Auto-stop on silence (VAD UX, A25), push-to-talk polish,
   per-app behaviour. Code-switching (A24) needs engine work,
   not shell work.
10. Persian digits/spoken numbers (A23 remainder) behind the
    benchmark suite so regressions are visible.

## Engineering maturity

11. Fuzz WAV + manifest parsers (A31); kill -9 storage crash
    loop test; full mic→IME integration on emulator/device farm
    (A32/A38) when hardware exists.
12. targetSdk 35 with edge-to-edge insets + device verification
    (procedure in `apps/android/README.md`); iOS physical-device
    + App Group provisioning verification.
13. SHA-pin GitHub Actions (verify SHAs from a trusted source);
    reproducible builds investigation (A35); history format
    versioning if/when it next changes (A36).
14. Translation pass for the 71 non-en/fa doc trees (they still
    carry pre-0.2.2 Android claims); DEVICE_TESTING.md fa version.
15. Migrate mobile shells to the core dictation state machine
    (A15 remainder).
