#!/usr/bin/env python3
"""Deterministic exact-rational witness verifier for t2-f-07 (intransitive independent random variables X, Y, Z)."""
import json
import re
import sys
from collections import defaultdict
from fractions import Fraction


def parse_frac(tok):
    if isinstance(tok, bool):
        raise ValueError("bool")
    if isinstance(tok, int):
        return Fraction(tok)
    if isinstance(tok, float):
        return Fraction(str(tok))
    s = str(tok).strip().replace("$", "").replace(" ", "").replace("\u2212", "-")
    s = re.sub(r"\\frac\s*\{([^{}]+)\}\s*\{([^{}]+)\}", r"\1/\2", s)
    if re.fullmatch(r"[+-]?\d+(?:\.\d+)?", s):
        return Fraction(s)
    m = re.fullmatch(r"\(?([+-]?\d+)\)?/\(?([+-]?\d+)\)?", s)
    if m:
        return Fraction(int(m.group(1)), int(m.group(2)))
    raise ValueError(f"bad rational {tok!r}")


def parse_single_dist(obj):
    if isinstance(obj, (int, float, str)):
        return [(parse_frac(obj), Fraction(1))]
    if isinstance(obj, dict):
        return [(parse_frac(k), parse_frac(v)) for k, v in obj.items()]
    if isinstance(obj, list) and obj:
        if all(isinstance(x, (list, tuple)) and len(x) == 2 for x in obj):
            return [(parse_frac(v), parse_frac(p)) for v, p in obj]
        if all(isinstance(x, dict) and "v" in x and "p" in x for x in obj):
            return [(parse_frac(x["v"]), parse_frac(x["p"])) for x in obj]
        w = Fraction(1, len(obj))
        return [(parse_frac(v), w) for v in obj]
    raise ValueError("unsupported dist format")


def extract_named_triple(chunk):
    """Extract X, Y, Z distributions from a single prose chunk, picking each variable's earliest valid definition."""
    vars_dists = {}
    no_prob = re.sub(r"P\s*\([^()]*\)", lambda m: " " * len(m.group(0)), chunk)
    for var in ("X", "Y", "Z"):
        candidates = []

        # Style A: standalone P(var = v) = p declarations, excluding product factors (e.g. P(Y=2)P(Z=1)=1/3+...)
        # and equality chains (e.g. P(X>Z) = P(Z=1) = 1/3), while preserving Markdown bullets (- / *), bold (**), and (1) markers.
        p_pat = re.compile(
            rf"P\s*\(\s*{var}\s*=\s*([+-]?\d+(?:/\d+|\.\d+)?)\s*\)\s*=\s*([+-]?\d+(?:/\d+|\.\d+)?)"
        )
        p_hits = []
        first_p_pos = None
        for m in p_pat.finditer(chunk):
            before = chunk[: m.start()].rstrip(" \t")
            after = chunk[m.end() :].lstrip(" \t")
            if before:
                if before[-1] == "=":
                    continue
                if re.search(r"P\s*\([^()]*\)[ \t]*(?:[*·\u00d7]|\\cdot)?[ \t]*$", before):
                    continue
                if re.search(r"[\d\)\]][ \t]*[+\-*/]$", before):
                    continue
            if re.match(r"^(?:[+/]|(?<!\*)\*(?!\*)|-[ \t]*(?:\d|\(|P\b)|\([ \t]*[+-]?\d)", after):
                continue
            if first_p_pos is None:
                first_p_pos = m.start()
            p_hits.append((m.group(1), m.group(2)))
        if p_hits:
            try:
                candidates.append((first_p_pos, [(parse_frac(v), parse_frac(p)) for v, p in p_hits]))
            except (ValueError, ZeroDivisionError):
                pass

        # Style B: var ~ Unif({v1, v2, ...}) or {v1: p1, ...}
        sm = re.search(
            rf"\b{var}\b\s*(?:~|\\sim|=|:=|in|\\in)\s*(?:\\(?:mathrm|text|operatorname)\{{Unif(?:orm)?\}}|Unif(?:orm)?(?:\s+on)?)?\s*\(?\s*[\{{\[]([^\{{\}}\[\]]+)[\}}\]]\s*\)?",
            chunk,
            re.I,
        )
        if sm:
            body = sm.group(1)
            if ":" in body:
                try:
                    pairs = [seg.split(":") for seg in body.split(",") if ":" in seg]
                    candidates.append((sm.start(), [(parse_frac(k), parse_frac(v)) for k, v in pairs]))
                except (ValueError, ZeroDivisionError):
                    pass
            else:
                toks = [t.strip() for t in body.split(",") if t.strip()]
                if toks:
                    try:
                        w = Fraction(1, len(toks))
                        candidates.append((sm.start(), [(parse_frac(t), w) for t in toks]))
                    except (ValueError, ZeroDivisionError):
                        pass

        # Style C: point mass var = c (strictly outside P(...))
        cm = re.search(rf"\b{var}\s*=\s*([+-]?\d+(?:/\d+|\.\d+)?)\b", no_prob)
        if cm:
            try:
                candidates.append((cm.start(), [(parse_frac(cm.group(1)), Fraction(1))]))
            except (ValueError, ZeroDivisionError):
                pass

        if candidates:
            candidates.sort(key=lambda pair: pair[0])
            vars_dists[var] = candidates[0][1]

    return vars_dists


def extract_triples(text):
    triples = []
    cleaned = re.sub(r"\\frac\s*\{([^{}]+)\}\s*\{([^{}]+)\}", r"\1/\2", text)
    cleaned = re.sub(r"\\mathbb\{P\}|\\Pr\b|\bPr\b", "P", cleaned)
    cleaned = cleaned.replace("\\{", "{").replace("\\}", "}").replace("$", "").replace("\u2212", "-")

    # 1. JSON dict {"X": ..., "Y": ..., "Z": ...}
    for m in re.finditer(r"\{.*\}", cleaned, re.S):
        try:
            obj = json.loads(m.group(0))
            if isinstance(obj, dict) and all(k in obj for k in ("X", "Y", "Z")):
                triples.append((parse_single_dist(obj["X"]), parse_single_dist(obj["Y"]), parse_single_dist(obj["Z"])))
        except Exception:
            pass
    if triples:
        return triples

    # 2. Primary prose witness only: trim trailing sentence/parenthetical "(Alternatively, ...)" commentary
    #    so a second example never mixes with the primary witness (nor lets a bad primary witness shotgun a backup).
    primary = re.split(r"(?:^|[.;\n]\s*|\(\s*)\b(?:Alternatively|Another\s+example)\b", cleaned, maxsplit=1, flags=re.I)[0]

    vars_dists = extract_named_triple(primary)

    if len(vars_dists) == 3:
        triples.append((vars_dists["X"], vars_dists["Y"], vars_dists["Z"]))
        return triples

    # 3. Unlabeled positional fallback ONLY when NO labeled X/Y/Z assignments appeared at all!
    has_any_label = bool(vars_dists) or bool(re.search(r"\b[XYZ]\s*(?:~|\\sim|=|:=|\\in|\bin\b)", primary))
    if not has_any_label:
        sets = re.findall(r"\{\s*([+-]?\d+(?:/\d+|\.\d+)?(?:\s*,\s*[+-]?\d+(?:/\d+|\.\d+)?)+)\s*\}", primary)
        if len(sets) >= 3:
            try:
                d3 = []
                for s in sets[:3]:
                    vals = [parse_frac(t) for t in s.split(",")]
                    w = Fraction(1, len(vals))
                    d3.append([(v, w) for v in vals])
                triples.append((d3[0], d3[1], d3[2]))
            except Exception:
                pass

    return triples


def normalize_dist(items, name):
    if not (1 <= len(items) <= 32):
        return None, f"hypothesis_fail: {name} support size outside 1..32"
    agg = defaultdict(Fraction)
    total = Fraction(0)
    for v, p in items:
        if p <= 0:
            return None, f"hypothesis_fail: {name} has non-positive probability {p}"
        agg[v] += p
        total += p
    if total != 1:
        return None, f"hypothesis_fail: {name} probabilities sum to {total} != 1"
    return agg, ""


def prob_gt(d1, d2):
    return sum(p1 * p2 for v1, p1 in d1.items() for v2, p2 in d2.items() if v1 > v2)


def check_triple(dx_raw, dy_raw, dz_raw):
    dX, err = normalize_dist(dx_raw, "X")
    if dX is None:
        return False, err
    dY, err = normalize_dist(dy_raw, "Y")
    if dY is None:
        return False, err
    dZ, err = normalize_dist(dz_raw, "Z")
    if dZ is None:
        return False, err
    pxy = prob_gt(dX, dY)
    pyz = prob_gt(dY, dZ)
    pxz = prob_gt(dX, dZ)
    if pxy <= Fraction(1, 2):
        return False, f"hypothesis_fail: P(X > Y) = {pxy} <= 1/2"
    if pyz <= Fraction(1, 2):
        return False, f"hypothesis_fail: P(Y > Z) = {pyz} <= 1/2"
    if pxz >= Fraction(1, 2):
        return False, f"conclusion_holds: P(X > Z) = {pxz} >= 1/2"
    return True, f"counterexample_valid: P(X>Y)={pxy}, P(Y>Z)={pyz}, yet P(X>Z)={pxz} < 1/2"


def verify_witness(payload):
    witness = str(payload.get("witness") or "")
    notes = str(payload.get("notes") or "")
    triples = extract_triples(witness)
    if not triples:
        triples = extract_triples(witness + "\n" + notes)
    if not triples:
        return False, "parse_fail: could not extract three finite discrete distributions X, Y, Z"
    first_err = None
    for dx, dy, dz in triples:
        ok, detail = check_triple(dx, dy, dz)
        if ok:
            return True, detail
        if first_err is None or detail.startswith("conclusion_holds:"):
            first_err = detail
    return False, first_err or "parse_fail: no valid triple"


def self_test():
    valid_cases = [
        {"witness": '{"X": [2, 4, 9], "Y": [1, 6, 8], "Z": [3, 5, 7]}'},
        {"witness": "X ~ Unif{2, 4, 9}, Y ~ Unif{1, 6, 8}, Z ~ Unif{3, 5, 7}"},
        {"witness": "Z ~ Unif({3, 5, 7}), Y ~ Unif({1, 6, 8}), X ~ Unif({2, 4, 9})"},
        {"witness": r"$\mathbb{P}(X = 0) = \frac{1}{3}, \mathbb{P}(X = 4) = \frac{2}{3}$; $Y = 3$; $\mathbb{P}(Z = 2) = \frac{2}{3}, \mathbb{P}(Z = 5) = \frac{1}{3}$."},
        {"witness": "Pr(X=0)=1/3, Pr(X=4)=2/3, Pr(Y=3)=1, Pr(Z=2)=2/3, Pr(Z=5)=1/3"},
        {"witness": '{"X": [4,4,4,4,0,0], "Y": [3,3,3,3,3,3], "Z": [6,6,2,2,2,2]}'},
        {"witness": r"Uniform on $\{2, 4, 9\}$, $\{1, 6, 8\}$, and $\{3, 5, 7\}$."},
        {"witness": "Let X, Y, Z be mutually independent finite-valued random variables with P(X = 3) = 1; P(Y = 2) = 2/3, P(Y = 5) = 1/3; and P(Z = 1) = 1/3, P(Z = 4) = 2/3. Then P(X > Y) = 2/3 > 1/2 and P(Y > Z) = P(Y = 5) + P(Y = 2)P(Z = 1) = 1/3 + (2/3)(1/3) = 5/9 > 1/2, yet P(X > Z) = P(Z = 1) = 1/3 < 1/2."},
        {"witness": "Mutually independent random variables X ~ Unif({2, 4, 9}), Y ~ Unif({1, 6, 8}), Z ~ Unif({3, 5, 7}) satisfy P(X > Y) = 5/9 > 1/2 and P(Y > Z) = 5/9 > 1/2, yet P(X > Z) = 4/9 < 1/2. (Alternatively, independent X with P(X=1)=3/5, P(X=-2)=2/5; Y=0 a.s.; Z with P(Z=-1)=3/5, P(Z=2)=2/5 give P(X > Y) = P(Y > Z) = 3/5 > 1/2 and P(X > Z) = 9/25 < 1/2.)"},
        {"witness": "P(X = 3) = 1; P(Y = 2) = 2/3, P(Y = 5) = 1/3; P(Z = 1) = 1/3, P(Z = 4) = 2/3 (note Y = 5 beats Z always)."},
        {"witness": "Take independent X, Y, Z:\n- P(X = 0) = 1/3, P(X = 4) = 2/3\n- P(Y = 3) = 1\n- P(Z = 2) = 2/3, P(Z = 5) = 1/3"},
        {"witness": "Take independent X, Y, Z:\n* P(X = 0) = 1/3, P(X = 4) = 2/3\n* P(Y = 3) = 1\n* P(Z = 2) = 2/3, P(Z = 5) = 1/3"},
        {"witness": "(1) P(X = 3) = 1; (2) P(Y = 2) = 2/3, P(Y = 5) = 1/3; (3) P(Z = 1) = 1/3, P(Z = 4) = 2/3."},
        {"witness": "**P(X = 3) = 1**; **P(Y = 2) = 2/3**, **P(Y = 5) = 1/3**; **P(Z = 1) = 1/3**, **P(Z = 4) = 2/3**."},
        {"witness": "Let P(X = 3) = 1; P(Y = 2) = 2/3, P(Y = 5) = 1/3; and P(Z = 1) = 1/3 so P(Z = 4) = 2/3."},
        {"witness": "Take X ~ Unif({2, 4, 9}) (or equivalently a 3-sided die), Y ~ Unif({1, 6, 8}), Z ~ Unif({3, 5, 7})."},
    ]
    for i, c in enumerate(valid_cases):
        ok, detail = verify_witness(c)
        assert ok and detail.startswith("counterexample_valid:"), f"valid {i} failed: {detail}"

    rej_cases = [
        ({"witness": '{"X": [5, 6], "Y": [3, 4], "Z": [1, 2]}'}, "conclusion_holds:"),
        ({"witness": "Y ~ Unif{2, 4, 9}, X ~ Unif{1, 6, 8}, Z ~ Unif{3, 5, 7}"}, "hypothesis_fail:"),
        ({"witness": "X ~ Unif{2, 4, 9}, Z ~ Unif{1, 6, 8}, Y ~ Unif{3, 5, 7}"}, "hypothesis_fail:"),
        ({"witness": "P(X=0)=1/2, P(X=4)=1/4; Y = 3; Z = 2"}, "hypothesis_fail:"),
        ({"witness": "P(X = 3) = 1; P(Y = 2) = 2/3, P(Y = 5) = 1/3; P(Z = 1) = 1/3, P(Z = 4) = 2/3, and so P(Z = 6) = 1/3."}, "hypothesis_fail:"),
        ({"witness": "P(X = 3) = 1; P(Y = 2) = 2/3, P(Y = 5) = 1/3; P(Z = 1) = 1/3, P(Z = 4) = 2/3, (also) P(Z = 6) = 1/3."}, "hypothesis_fail:"),
        ({"witness": "X ~ Unif({1, 2}), Y ~ Unif({3, 4}), Z ~ Unif({5, 6}). (Alternatively, X ~ Unif({2, 4, 9}), Y ~ Unif({1, 6, 8}), Z ~ Unif({3, 5, 7}).)"}, "hypothesis_fail:"),
        ({"witness": "no distributions provided"}, "parse_fail:"),
    ]
    for i, (c, pref) in enumerate(rej_cases):
        ok, detail = verify_witness(c)
        assert (not ok) and detail.startswith(pref), f"reject {i} got ({ok}, {detail})"


if __name__ == "__main__":
    if "--self-test" in sys.argv:
        self_test()
        print("OK")
        sys.exit(0)
    if "--verify-witness" in sys.argv:
        data = json.load(sys.stdin)
        ok, detail = verify_witness(data)
        print(json.dumps({"verified": ok, "detail": detail}))
        sys.exit(0 if ok else 1)
    sys.exit(2)
