#!/usr/bin/env python3
"""Build a labelled synthetic speech-to-subtitle evaluation set.

Why synthetic: the repo has no original-language reference subtitles
for real media, and judging English recognition against Persian
subtitles translated back to English measures translation noise, not
ASR. This set instead synthesizes speech with Piper (exact reference
text and known sentence spans), then derives controlled hard
conditions: quiet speech, speech over music/noise at set SNRs, fast
speech, silence/music/noise negatives (hallucination checks), and
long-form files with quiet sentences at the beginning/middle/end.

It measures recall/regression behaviour of the media pipeline. It is
NOT a substitute for real-media accuracy: TTS is far easier than real
dialogue. Keep the same generated set for every experiment.

Requires the Piper venv used for the repo samples, e.g.:
  ~/workspace/avatype/.work/venv/bin/python benchmarks/make_synthetic_eval.py \
      --piper-dir ~/workspace/avatype/.work/piper --out /tmp/avatype-eval

Output: WAV files (16 kHz mono) + manifest.json with, per item:
id, audio, language, condition, reference text, and speech spans
[[start_s, end_s], ...] (sentence-level, from synthesis layout).
"""
import argparse
import json
import math
import os
import sys
import wave

import numpy as np

SR = 16000

EN_SENTENCES = [
    "The train leaves the station early in the morning.",
    "She opened the window and listened to the rain.",
    "We need to finish this report before Friday afternoon.",
    "The old house at the end of the street is empty now.",
    "He whispered the answer so nobody else could hear it.",
    "Please bring the documents when you come to the office.",
]
FA_SENTENCES = [
    "قطار صبح زود از ایستگاه حرکت می‌کند.",
    "او پنجره را باز کرد و به صدای باران گوش داد.",
    "ما باید این گزارش را تا بعدازظهر جمعه تمام کنیم.",
    "خانه قدیمی انتهای خیابان حالا خالی است.",
    "او جواب را آهسته گفت تا کسی نشنود.",
    "لطفاً وقتی به دفتر می‌آیی مدارک را بیاور.",
]


def synth(voice, text, length_scale=1.0):
    from piper_tts.config import SynthesisConfig

    cfg = SynthesisConfig(length_scale=length_scale)
    chunks = []
    rate = None
    for chunk in voice.synthesize(text, syn_config=cfg):
        rate = chunk.sample_rate
        chunks.append(np.frombuffer(chunk.audio_int16_bytes, dtype=np.int16))
    audio = np.concatenate(chunks).astype(np.float64) / 32768.0
    if rate != SR:  # linear resample; Piper voices here are 22050 Hz
        n = int(round(len(audio) * SR / rate))
        audio = np.interp(np.linspace(0, len(audio) - 1, n), np.arange(len(audio)), audio)
    return audio


def write_wav(path, audio):
    pcm = np.clip(audio, -1.0, 1.0)
    with wave.open(path, "wb") as w:
        w.setnchannels(1)
        w.setsampwidth(2)
        w.setframerate(SR)
        w.writeframes((pcm * 32767).astype(np.int16).tobytes())


def rms(a):
    return float(np.sqrt(np.mean(np.square(a)))) if len(a) else 0.0


def music(seconds, seed=7):
    """Deterministic chord-pad loop standing in for a music bed."""
    rng = np.random.default_rng(seed)
    t = np.arange(int(seconds * SR)) / SR
    out = np.zeros_like(t)
    chords = [(220.0, 261.63, 329.63), (174.61, 220.0, 261.63),
              (196.0, 246.94, 293.66), (164.81, 196.0, 246.94)]
    bar = 2.0
    for i, chord in enumerate(chords * int(seconds / (bar * 4) + 1)):
        seg = slice(int(i * bar * SR), min(len(t), int((i + 1) * bar * SR)))
        if seg.start >= len(t):
            break
        env = np.hanning(seg.stop - seg.start)
        for f in chord:
            out[seg] += 0.33 * np.sin(2 * math.pi * f * t[seg]) * env
            out[seg] += 0.12 * np.sin(2 * math.pi * f * 2 * t[seg]) * env
    out += 0.02 * rng.standard_normal(len(t))  # slight texture
    return out / max(rms(out), 1e-9)


def noise(seconds, seed=11):
    rng = np.random.default_rng(seed)
    white = rng.standard_normal(int(seconds * SR))
    # crude pink-ish tilt
    pink = np.convolve(white, np.ones(16) / 16, mode="same")
    return pink / max(rms(pink), 1e-9)


def mix_at_snr(speech, bed, snr_db):
    target = rms(speech) / (10 ** (snr_db / 20.0))
    return speech + bed[: len(speech)] * target


def layout(parts):
    """parts: [(audio, gap_after_s, is_speech)] -> (audio, spans)."""
    out, spans, pos = [], [], 0.0
    for audio, gap, is_speech in parts:
        if is_speech:
            spans.append([round(pos, 3), round(pos + len(audio) / SR, 3)])
        out.append(audio)
        pos += len(audio) / SR
        if gap:
            out.append(np.zeros(int(gap * SR)))
            pos += gap
    return np.concatenate(out), spans


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--piper-dir", required=True)
    ap.add_argument("--out", required=True)
    args = ap.parse_args()
    os.makedirs(args.out, exist_ok=True)

    from piper_tts import PiperVoice

    voices = {
        "en": PiperVoice.load(os.path.join(args.piper_dir, "en_US-lessac-medium.onnx")),
        "fa": PiperVoice.load(os.path.join(args.piper_dir, "fa_IR-ganji-medium.onnx")),
    }
    sentences = {"en": EN_SENTENCES, "fa": FA_SENTENCES}
    base = {lang: [synth(voices[lang], s) for s in sentences[lang]] for lang in voices}
    fast = {lang: synth(voices[lang], sentences[lang][2], length_scale=0.72) for lang in voices}

    items = []

    def add(item_id, lang, condition, audio, reference, spans):
        path = f"{item_id}.wav"
        write_wav(os.path.join(args.out, path), audio)
        items.append({
            "id": item_id, "audio": path, "language": lang,
            "condition": condition, "reference": reference,
            "speech_spans": spans, "duration_s": round(len(audio) / SR, 3),
        })

    for lang in ("en", "fa"):
        s = sentences[lang]
        # clean single sentences
        for i in range(3):
            audio, spans = layout([(np.zeros(SR // 2), 0, False), (base[lang][i], 0.5, True)])
            add(f"{lang}-clean-{i}", lang, "clean", audio, s[i], spans)
        # quiet: -18..-44 dB relative to clean (find the VAD cliff)
        for db in (18, 28, 38, 44):
            audio, spans = layout([(np.zeros(SR // 2), 0, False),
                                   (base[lang][3] * 10 ** (-db / 20.0), 0.5, True)])
            add(f"{lang}-quiet{db}", lang, f"quiet-{db}db", audio, s[3], spans)
        # speech over music / noise
        for snr in (10, 0, -5):
            speech = base[lang][4]
            bed = music(len(speech) / SR + 1)
            audio, spans = layout([(bed[: SR // 2] * rms(speech), 0, False),
                                   (mix_at_snr(speech, bed[SR // 2:], snr), 0, True)])
            add(f"{lang}-music{snr}", lang, f"music-snr{snr}", audio, s[4], spans)
        speech = base[lang][5]
        audio, spans = layout([(np.zeros(SR // 2), 0, False),
                               (mix_at_snr(speech, noise(len(speech) / SR + 1), 5), 0.5, True)])
        add(f"{lang}-noise5", lang, "noise-snr5", audio, s[5], spans)
        # speech starting at t=0 and ending at EOF (no lead/tail silence)
        audio, spans = layout([(base[lang][0], 0, True)])
        add(f"{lang}-edges", lang, "edges-no-silence", audio, s[0], spans)
        # muffled/quiet: low-passed (moving average) + -20 dB
        muffled = np.convolve(base[lang][1], np.ones(24) / 24, mode="same") * 10 ** (-20 / 20.0)
        audio, spans = layout([(np.zeros(SR // 2), 0, False), (muffled, 0.5, True)])
        add(f"{lang}-muffled", lang, "muffled-quiet", audio, s[1], spans)
        # fast speech
        audio, spans = layout([(np.zeros(SR // 2), 0, False), (fast[lang], 0.5, True)])
        add(f"{lang}-fast", lang, "fast", audio, s[2], spans)
        # long-form: quiet sentence at beginning, middle and end,
        # normal sentences between, 2.5 s gaps (beyond merge window)
        quiet = lambda a: a * 10 ** (-24 / 20.0)
        parts = [
            (quiet(base[lang][0]), 2.5, True),
            (base[lang][1], 2.5, True),
            (quiet(base[lang][2]), 2.5, True),
            (base[lang][3], 2.5, True),
            (quiet(base[lang][4]), 0.5, True),
        ]
        audio, spans = layout(parts)
        add(f"{lang}-long-quiet", lang, "long-quiet-edges", audio,
            " ".join(s[i] for i in (0, 1, 2, 3, 4)), spans)
        # long-form clean control, same layout at full level
        parts = [(base[lang][i], 2.5 if i < 4 else 0.5, True) for i in range(5)]
        audio, spans = layout(parts)
        add(f"{lang}-long-clean", lang, "long-clean", audio,
            " ".join(s[i] for i in range(5)), spans)

    # negatives: no speech at all (hallucination checks)
    add("neg-silence", "en", "silence", np.zeros(8 * SR), "", [])
    add("neg-music", "en", "music-only", music(10) * 0.15, "", [])
    add("neg-noise", "en", "noise-only", noise(10) * 0.08, "", [])

    manifest = {"sample_rate": SR, "items": items}
    with open(os.path.join(args.out, "manifest.json"), "w", encoding="utf-8") as f:
        json.dump(manifest, f, ensure_ascii=False, indent=1)
    print(f"wrote {len(items)} items to {args.out}")


if __name__ == "__main__":
    sys.exit(main())
