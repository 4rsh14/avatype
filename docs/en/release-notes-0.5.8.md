# AvaType 0.5.8 release notes

ASR speech-recall and keyboard uppercase fix release.
Android versionCode 15 / iOS build 15.

## What is fixed

- **Keyboard layouts audited against national standards;
  RTL rows no longer mirrored.** Persian/Arabic/Urdu/
  Kurdish/Hebrew rows rendered right-to-left, so Persian
  appeared to start چ ح خ ه ع from the left. Rows are
  physical positions and now always render left-to-right:
  Persian matches ISIRI/Gboard (ض leftmost, ژ its own key,
  no shift key). German/Czech/etc. QWERTZ, French AZERTY,
  Turkish Q, Scandinavian and other national Latin rows
  replace generic QWERTY + long-press; Hindi/Marathi use
  InScript; Indic/SE-Asian grids gained dependent-sign
  rows; broken Kazakh/Urdu/Kurdish rows (missing and
  duplicate letters) are fixed. Per-language basis:
  docs/en/keyboard-design.md.
- **Shift types uppercase again in cased-script keyboards.**
  In 0.5.7 the generated Cyrillic (Russian, Ukrainian,
  Bulgarian, Serbian, Macedonian, Kazakh, Kyrgyz, Tajik,
  Tatar, Bashkir, Mongolian, Belarusian), Greek, Armenian
  and Georgian layouts had no shifted form, so shift
  produced no uppercase and those keyboards were
  effectively lowercase-only. Shifted forms are now derived
  from the Unicode uppercase mapping (including Greek
  final sigma → Σ and Georgian Mtavruli capitals); caseless
  scripts (Arabic, Indic, Hebrew, kana, …) are unchanged.
- **Media/subtitle transcription misses less speech.** An
  audit found double VAD filtering (quiet dialogue was
  re-filtered at a stricter inner threshold), pause
  compression deleting long "unvoiced" middles, no gain
  normalization, and no recovery for partially missed
  segments. 0.5.8 matches the inner/outer VAD thresholds,
  adds per-segment gain normalization, a cost-capped
  suspicious-gap recovery pass with a hallucination gate,
  empty-segment retry, and text+time boundary dedup. All
  segmentation knobs are tunable via CLI/agent/MCP.
  Synthetic labelled eval (35 items, 442 reference words):
  WER 6.11% → 5.20%, word recall 95.25% → 96.15%, zero
  words on silence/music/noise negatives, runtime
  unchanged. Details and limits: docs/en/asr-recall.md.

## Honest limits

Evidence is compiled/unit plus the synthetic eval above;
physical Galaxy A52s verification (including the
0.5.7 → 0.5.8 in-app update and the fixed keyboards on a
real phone) is still pending. The eval set is synthetic
and small — it shows the direction, not a real-world WER
claim. Han characters still cannot be typed (no candidate
engine); zh/yue dictation works.
