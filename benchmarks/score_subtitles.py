#!/usr/bin/env python3
"""Score subtitle output against a labelled evaluation manifest.

Unlike run_benchmark.py (whole-utterance WER/CER through
`avatype transcribe`, which bypasses media VAD segmentation), this
scores the media/subtitle path: given SRT files produced by
`avatype transcribe-media` + `export-subtitles`, it reports per item
and per condition:

- WER / CER (same fa-aware normalization as run_benchmark.py)
- word recall: reference words matched by the alignment / ref words
  (missed-dialogue rate = 1 - recall)
- insertions (hallucination proxy; on no-speech items every word is
  an insertion)
- speech coverage: fraction of reference speech-span time covered
  by cues, and cue precision (cue time inside speech spans)
- first-cue start error vs first speech span (beginning-dialogue
  check), cue count / fragmentation (cues per speech span)

Usage:
  score_subtitles.py --manifest eval/manifest.json --srt-dir results/
  score_subtitles.py --self-test
SRT files are named <item-id>.srt inside --srt-dir. Missing SRT =
error row (never silently scored as empty).
"""
import argparse
import json
import os
import re
import sys
import unicodedata


def normalize(text):
    text = unicodedata.normalize("NFC", text).lower()
    for a, b in [("ي", "ی"), ("ك", "ک"), ("ة", "ه"), ("ى", "ی"), ("ؤ", "و")]:
        text = text.replace(a, b)
    text = re.sub(r"[\u064b-\u0652\u0640\u200c]", "", text)  # diacritics, tatweel, ZWNJ
    text = re.sub(r"[^\w\s]", " ", text, flags=re.UNICODE)
    return text.split()


def align(ref, hyp):
    """Levenshtein alignment counts (sub, del, ins, matched)."""
    n, m = len(ref), len(hyp)
    dp = [[0] * (m + 1) for _ in range(n + 1)]
    for i in range(n + 1):
        dp[i][0] = i
    for j in range(m + 1):
        dp[0][j] = j
    for i in range(1, n + 1):
        for j in range(1, m + 1):
            dp[i][j] = min(
                dp[i - 1][j] + 1,
                dp[i][j - 1] + 1,
                dp[i - 1][j - 1] + (0 if ref[i - 1] == hyp[j - 1] else 1),
            )
    sub = dele = ins = matched = 0
    i, j = n, m
    while i > 0 or j > 0:
        if i > 0 and j > 0 and dp[i][j] == dp[i - 1][j - 1] + (0 if ref[i - 1] == hyp[j - 1] else 1):
            if ref[i - 1] == hyp[j - 1]:
                matched += 1
            else:
                sub += 1
            i, j = i - 1, j - 1
        elif i > 0 and dp[i][j] == dp[i - 1][j] + 1:
            dele += 1
            i -= 1
        else:
            ins += 1
            j -= 1
    return sub, dele, ins, matched


def parse_srt(text):
    cues = []
    for block in re.split(r"\n\s*\n", text.strip()):
        lines = [l for l in block.splitlines() if l.strip()]
        if not lines:
            continue
        timing = next((l for l in lines if "-->" in l), None)
        if timing is None:
            continue
        start, end = [parse_ts(p) for p in timing.split("-->")]
        body = " ".join(l for l in lines if "-->" not in l and not l.strip().isdigit())
        cues.append((start, end, body))
    return cues


def parse_ts(s):
    s = s.strip().replace(".", ",")
    h, m, rest = s.split(":")
    sec, ms = rest.split(",")
    return int(h) * 3600 + int(m) * 60 + int(sec) + int(ms) / 1000.0


def overlap(a, b):
    return max(0.0, min(a[1], b[1]) - max(a[0], b[0]))


def score_item(item, cues):
    ref = normalize(item["reference"])
    hyp = normalize(" ".join(c[2] for c in cues))
    sub, dele, ins, matched = align(ref, hyp)
    ref_chars = list(" ".join(ref))
    hyp_chars = list(" ".join(hyp))
    c_sub, c_del, c_ins, _ = align(ref_chars, hyp_chars)
    spans = item.get("speech_spans") or []
    span_total = sum(e - s for s, e in spans)
    cue_total = sum(e - s for s, e, _ in cues)
    covered = sum(overlap((s, e), (cs, ce)) for s, e in spans for cs, ce, _ in cues)
    return {
        "id": item["id"], "condition": item["condition"], "language": item["language"],
        "ref_words": len(ref), "hyp_words": len(hyp),
        "wer": (sub + dele + ins) / len(ref) if ref else (0.0 if not hyp else float(len(hyp))),
        "cer": (c_sub + c_del + c_ins) / len(ref_chars) if ref_chars else (0.0 if not hyp_chars else 1.0),
        "word_recall": matched / len(ref) if ref else 1.0,
        "insertions": ins, "deletions": dele, "substitutions": sub,
        "coverage": covered / span_total if span_total else None,
        "cue_precision": covered / cue_total if cue_total else None,
        "first_cue_error_s": (cues[0][0] - spans[0][0]) if cues and spans else None,
        "cues": len(cues),
        "cues_per_span": len(cues) / len(spans) if spans else None,
        "hyp_text": " ".join(c[2] for c in cues),
    }


def summarize(rows):
    def agg(group):
        ref = sum(r["ref_words"] for r in group)
        err = sum(r["substitutions"] + r["deletions"] + r["insertions"] for r in group)
        matched = sum(r["word_recall"] * r["ref_words"] for r in group)
        cov = [r["coverage"] for r in group if r["coverage"] is not None]
        return {
            "items": len(group), "ref_words": ref,
            "wer": err / ref if ref else None,
            "word_recall": matched / ref if ref else None,
            "insertions": sum(r["insertions"] for r in group),
            "coverage": sum(cov) / len(cov) if cov else None,
        }

    out = {"overall": agg(rows), "by_condition": {}}
    for cond in sorted({r["condition"] for r in rows}):
        out["by_condition"][cond] = agg([r for r in rows if r["condition"] == cond])
    return out


def self_test():
    item = {"id": "t", "condition": "clean", "language": "en",
            "reference": "the train leaves early", "speech_spans": [[0.5, 2.5]]}
    cues = parse_srt("1\n00:00:00,500 --> 00:00:02,500\nthe train leaves early\n")
    r = score_item(item, cues)
    assert r["wer"] == 0 and r["word_recall"] == 1 and abs(r["coverage"] - 1) < 1e-9, r
    r = score_item(item, [])
    assert r["word_recall"] == 0 and r["coverage"] == 0, r
    neg = {"id": "n", "condition": "silence", "language": "en", "reference": "", "speech_spans": []}
    r = score_item(neg, parse_srt("1\n00:00:01,000 --> 00:00:02,000\nhello there\n"))
    assert r["insertions"] == 2, r
    assert normalize("می‌رود ي ك") == ["میرود", "ی", "ک"], normalize("می‌رود ي ك")
    print("self-test ok (4 checks)")


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--manifest")
    ap.add_argument("--srt-dir")
    ap.add_argument("--out-json")
    ap.add_argument("--self-test", action="store_true")
    args = ap.parse_args()
    if args.self_test:
        self_test()
        return 0
    with open(args.manifest, encoding="utf-8") as f:
        manifest = json.load(f)
    rows, errors = [], []
    for item in manifest["items"]:
        path = os.path.join(args.srt_dir, item["id"] + ".srt")
        if not os.path.exists(path):
            errors.append(item["id"])
            continue
        with open(path, encoding="utf-8") as f:
            rows.append(score_item(item, parse_srt(f.read())))
    result = {"summary": summarize(rows), "items": rows, "missing_srt": errors}
    print(json.dumps(result["summary"], ensure_ascii=False, indent=1))
    for r in rows:
        print(f"{r['id']:16} {r['condition']:16} WER {r['wer']:.2f} recall {r['word_recall']:.2f} "
              f"ins {r['insertions']} cov {r['coverage'] if r['coverage'] is None else round(r['coverage'],2)} "
              f"cues {r['cues']}")
    if errors:
        print(f"MISSING SRT (not scored): {errors}", file=sys.stderr)
    if args.out_json:
        with open(args.out_json, "w", encoding="utf-8") as f:
            json.dump(result, f, ensure_ascii=False, indent=1)
    return 1 if errors else 0


if __name__ == "__main__":
    sys.exit(main())
