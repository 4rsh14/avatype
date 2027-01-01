#!/usr/bin/env python3
"""Benchmark AvaType offline translation (TinyTranslate / Bergamot).

Runs the real `avatype-agent translate --stdin` path (engine
selected with --engine, TinyTranslate beam with --beam) over
a deterministic stride sample of FLORES-200 devtest sentences in
both directions and reports chrF++ / BLEU against the FLORES
references plus wall-clock latency.

FLORES-200 is CC-BY-SA-4.0 (Meta AI / NLLB team) and is NOT
vendored in this repo; download it yourself:

    curl -LO https://dl.fbaipublicfiles.com/nllb/flores200_dataset.tar.gz
    tar --no-same-owner -xzf flores200_dataset.tar.gz

Usage:
    python3 scripts/benchmark-translation.py \
        --agent target/release/avatype-agent \
        --model-dir ~/.local/share/avatype/models \
        --flores-dir ./flores200_dataset/devtest \
        --sentences 100 [--out results.json]

The translation models must already be downloaded
(`avatype-agent translate download --from fa --to en --engine
tinytranslate` and the reverse, likewise for bergamot). Metrics: chrF++ (char n-grams 1..6 + word n-grams 1..2,
beta=2, corpus-level, whitespace kept) implemented here; BLEU-4
corpus-level with simple regex tokenization (not sacrebleu's
13a tokenizer — labelled as such wherever numbers are quoted).
"""
import argparse
import collections
import json
import math
import pathlib
import re
import subprocess
import sys
import time


def ngrams(seq, n):
    return collections.Counter(tuple(seq[i:i + n]) for i in range(len(seq) - n + 1))


def chrfpp(hypotheses, references, char_order=6, word_order=2, beta=2.0):
    """Corpus chrF++ as in sacrebleu defaults (eps smoothing off)."""
    precisions = []
    recalls = []
    for order in range(1, char_order + 1):
        match = hyp_total = ref_total = 0
        for hyp, ref in zip(hypotheses, references):
            h = ngrams(list(hyp), order)
            r = ngrams(list(ref), order)
            match += sum((h & r).values())
            hyp_total += sum(h.values())
            ref_total += sum(r.values())
        precisions.append(match / hyp_total if hyp_total else 0.0)
        recalls.append(match / ref_total if ref_total else 0.0)
    for order in range(1, word_order + 1):
        match = hyp_total = ref_total = 0
        for hyp, ref in zip(hypotheses, references):
            h = ngrams(hyp.split(), order)
            r = ngrams(ref.split(), order)
            match += sum((h & r).values())
            hyp_total += sum(h.values())
            ref_total += sum(r.values())
        precisions.append(match / hyp_total if hyp_total else 0.0)
        recalls.append(match / ref_total if ref_total else 0.0)
    avg_p = sum(precisions) / len(precisions)
    avg_r = sum(recalls) / len(recalls)
    if avg_p == 0 or avg_r == 0:
        return 0.0
    return 100.0 * (1 + beta ** 2) * avg_p * avg_r / (beta ** 2 * avg_p + avg_r)


TOKEN_RE = re.compile(r"\w+|[^\w\s]", re.UNICODE)


def bleu4(hypotheses, references):
    """Corpus BLEU-4, simple regex tokenization (not sacrebleu 13a)."""
    matches = [0] * 4
    totals = [0] * 4
    hyp_len = ref_len = 0
    for hyp, ref in zip(hypotheses, references):
        h = TOKEN_RE.findall(hyp)
        r = TOKEN_RE.findall(ref)
        hyp_len += len(h)
        ref_len += len(r)
        for order in range(1, 5):
            h_ngrams = ngrams(h, order)
            r_ngrams = ngrams(r, order)
            matches[order - 1] += sum((h_ngrams & r_ngrams).values())
            totals[order - 1] += sum(h_ngrams.values())
    if hyp_len == 0 or any(m == 0 for m in matches):
        return 0.0
    log_avg = sum(math.log(m / t) for m, t in zip(matches, totals)) / 4
    brevity = 1.0 if hyp_len > ref_len else math.exp(1 - ref_len / hyp_len)
    return 100.0 * brevity * math.exp(log_avg)


def translate(agent, model_dir, source, target, sentences, engine, beam):
    started = time.perf_counter()
    proc = subprocess.run(
        [agent, "--json", "--model-dir", model_dir, "translate",
         "--from", source, "--to", target, "--engine", engine,
         "--beam", str(beam), "--stdin"],
        input="\n".join(sentences) + "\n",
        capture_output=True, text=True, check=True,
    )
    wall = time.perf_counter() - started
    data = json.loads(proc.stdout)["data"]
    return data["translations"], data["elapsed_ms"], wall


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--agent", default="target/release/avatype-agent")
    parser.add_argument("--model-dir", required=True)
    parser.add_argument("--flores-dir", required=True,
                        help="directory holding pes_Arab.devtest + eng_Latn.devtest")
    parser.add_argument("--sentences", type=int, default=100)
    parser.add_argument("--engine", default="tinytranslate",
                        choices=("auto", "tinytranslate", "bergamot"))
    parser.add_argument("--beam", type=int, default=1)
    parser.add_argument("--out", help="write full JSON results here")
    args = parser.parse_args()

    flores = pathlib.Path(args.flores_dir)
    fa = (flores / "pes_Arab.devtest").read_text(encoding="utf-8").splitlines()
    en = (flores / "eng_Latn.devtest").read_text(encoding="utf-8").splitlines()
    if len(fa) != len(en):
        sys.exit(f"FLORES files disagree: fa={len(fa)} en={len(en)}")
    # Deterministic stride sample across the whole devtest set,
    # so the 100 sentences are not one article's opening.
    stride = max(1, len(fa) // args.sentences)
    idx = list(range(0, len(fa), stride))[:args.sentences]
    fa_sample = [fa[i] for i in idx]
    en_sample = [en[i] for i in idx]

    results = {"sentences": len(idx), "indices": idx,
               "engine": args.engine, "beam": args.beam, "directions": {}}
    for source, target, src, ref in (
        ("fa", "en", fa_sample, en_sample),
        ("en", "fa", en_sample, fa_sample),
    ):
        hyps, elapsed_ms, wall = translate(
            args.agent, args.model_dir, source, target, src,
            args.engine, args.beam)
        empty = sum(1 for h in hyps if not h.strip())
        # Per-sentence chrF++ for qualitative worst-case reporting.
        per_sentence = [chrfpp([h], [r]) for h, r in zip(hyps, ref)]
        worst = sorted(range(len(hyps)), key=lambda i: per_sentence[i])[:3]
        results["directions"][f"{source}->{target}"] = {
            "chrfpp": round(chrfpp(hyps, ref), 2),
            "bleu4_simple_tokenization": round(bleu4(hyps, ref), 2),
            "empty_outputs": empty,
            "agent_elapsed_ms": elapsed_ms,
            "wall_seconds": round(wall, 3),
            "ms_per_sentence": round(elapsed_ms / len(src), 1),
            "hypotheses": hyps,
            "examples": [
                {"source": src[i], "reference": ref[i], "hypothesis": hyps[i]}
                for i in range(3)
            ],
            "worst_examples": [
                {"source": src[i], "reference": ref[i], "hypothesis": hyps[i],
                 "sentence_chrfpp": round(per_sentence[i], 1)}
                for i in worst
            ],
        }
        d = results["directions"][f"{source}->{target}"]
        print(f"{source}->{target}: chrF++ {d['chrfpp']}  "
              f"BLEU {d['bleu4_simple_tokenization']}  "
              f"empty {empty}  {d['ms_per_sentence']} ms/sentence "
              f"(agent elapsed {elapsed_ms} ms, wall {wall:.2f} s)")

    if args.out:
        pathlib.Path(args.out).write_text(
            json.dumps(results, ensure_ascii=False, indent=2), encoding="utf-8")
        print(f"wrote {args.out}")
    return 0


if __name__ == "__main__":
    sys.exit(main())
