#!/usr/bin/env python3
"""Deterministic exact-rational witness verifier for t2-dev-03 (E[X|Y]=E[Y|X]=0, dependent)."""
import ast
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
    s = str(tok).strip().replace("$", "").replace(" ", "")
    s = re.sub(r"\\frac\s*\{([^{}]+)\}\s*\{([^{}]+)\}", r"\1/\2", s)
    if re.fullmatch(r"[+-]?\d+(?:\.\d+)?", s):
        return Fraction(s)
    m = re.fullmatch(r"\(?([+-]?\d+)\)?/\(?([+-]?\d+)\)?", s)
    if m:
        return Fraction(int(m.group(1)), int(m.group(2)))
    raise ValueError(f"bad rational {tok!r}")


def extract_distributions(text):
    dists = []
    cleaned = re.sub(r"\\frac\s*\{([^{}]+)\}\s*\{([^{}]+)\}", r"\1/\2", text)
    cleaned = cleaned.replace("\\{", "{").replace("\\}", "}").replace("\\pm", "+-")

    # 1. JSON list/object [{"x":..., "y":..., "p":...}] or {"points": ...}
    for m in re.finditer(r"(\[[^\[\]]*\{.*?\}\s*\]|\{.*?\})", cleaned, re.S):
        try:
            obj = json.loads(m.group(0))
            pts = obj.get("points") if isinstance(obj, dict) else obj
            if isinstance(pts, list) and 2 <= len(pts) <= 64:
                parsed = []
                for it in pts:
                    if isinstance(it, dict) and "x" in it and "y" in it:
                        p = parse_frac(it["p"]) if "p" in it else Fraction(1, len(pts))
                        parsed.append((parse_frac(it["x"]), parse_frac(it["y"]), p))
                    elif isinstance(it, (list, tuple)) and len(it) in (2, 3):
                        p = parse_frac(it[2]) if len(it) == 3 else Fraction(1, len(pts))
                        parsed.append((parse_frac(it[0]), parse_frac(it[1]), p))
                if len(parsed) == len(pts):
                    dists.append(parsed)
        except Exception:
            pass

    # 2. Explicit P(X=x, Y=y) = p clauses
    pxy_re = re.compile(
        r"P\s*\(\s*X\s*=\s*([+-]?\d+(?:/\d+|\.\d+)?)\s*,\s*Y\s*=\s*([+-]?\d+(?:/\d+|\.\d+)?)\s*\)\s*=\s*([+-]?\d+(?:/\d+|\.\d+)?)",
        re.I,
    )
    pxy_hits = pxy_re.findall(cleaned)
    if len(pxy_hits) >= 2:
        try:
            dists.append([(parse_frac(x), parse_frac(y), parse_frac(p)) for x, y, p in pxy_hits])
        except Exception:
            pass

    # 3. Explicit 3-tuples (x, y, p) or 2-tuples (x, y) (handling +- shorthand like (+-1, 0))
    expanded = re.sub(
        r"\(\s*\+-\s*(\d+(?:/\d+|\.\d+)?)\s*,\s*([+-]?\d+(?:/\d+|\.\d+)?)\s*\)",
        r"(\1, \2), (-\1, \2)",
        cleaned,
    )
    expanded = re.sub(
        r"\(\s*([+-]?\d+(?:/\d+|\.\d+)?)\s*,\s*\+-\s*(\d+(?:/\d+|\.\d+)?)\s*\)",
        r"(\1, \2), (\1, -\2)",
        expanded,
    )
    tup3 = re.findall(
        r"\(\s*([+-]?\d+(?:/\d+|\.\d+)?)\s*,\s*([+-]?\d+(?:/\d+|\.\d+)?)\s*,\s*([+-]?\d+(?:/\d+|\.\d+)?)\s*\)",
        expanded,
    )
    if 2 <= len(tup3) <= 64:
        try:
            dists.append([(parse_frac(x), parse_frac(y), parse_frac(p)) for x, y, p in tup3])
        except Exception:
            pass

    tup2 = re.findall(
        r"\(\s*([+-]?\d+(?:/\d+|\.\d+)?)\s*,\s*([+-]?\d+(?:/\d+|\.\d+)?)\s*\)",
        expanded,
    )
    if 2 <= len(tup2) <= 64:
        try:
            pts = [(parse_frac(x), parse_frac(y)) for x, y in tup2]
            # Check if there is a matching set of uniform points (deduplicate if repeated in prose)
            uniq_pts = list(dict.fromkeys(pts))
            if len(uniq_pts) >= 2:
                w = Fraction(1, len(uniq_pts))
                dists.append([(x, y, w) for x, y in uniq_pts])
            if len(pts) != len(uniq_pts):
                w2 = Fraction(1, len(pts))
                dists.append([(x, y, w2) for x, y in pts])
        except Exception:
            pass

    return dists


def check_dist(pts):
    if not (2 <= len(pts) <= 64):
        return False, "hypothesis_fail: distribution must have between 2 and 64 outcomes"
    joint = defaultdict(Fraction)
    total = Fraction(0)
    for x, y, p in pts:
        if p <= 0:
            return False, f"hypothesis_fail: non-positive probability {p}"
        joint[(x, y)] += p
        total += p
    if total != 1:
        return False, f"hypothesis_fail: probabilities sum to {total} != 1"

    px = defaultdict(Fraction)
    py = defaultdict(Fraction)
    ex_given_y_num = defaultdict(Fraction)
    ey_given_x_num = defaultdict(Fraction)
    for (x, y), p in joint.items():
        px[x] += p
        py[y] += p
        ex_given_y_num[y] += x * p
        ey_given_x_num[x] += y * p

    for y, num in ex_given_y_num.items():
        if num != 0:
            return False, f"hypothesis_fail: E[X | Y={y}] = {num / py[y]} != 0"
    for x, num in ey_given_x_num.items():
        if num != 0:
            return False, f"hypothesis_fail: E[Y | X={x}] = {num / px[x]} != 0"

    for x, p_x in px.items():
        for y, p_y in py.items():
            if joint.get((x, y), Fraction(0)) != p_x * p_y:
                return (
                    True,
                    f"counterexample_valid: E[X|Y]=E[Y|X]=0 everywhere, but P(X={x},Y={y})={joint.get((x,y),0)} != {p_x*p_y}",
                )
    return False, "conclusion_holds: X and Y are independent"


def verify_witness(payload):
    witness = str(payload.get("witness") or "")
    notes = str(payload.get("notes") or "")
    dists = extract_distributions(witness)
    if not dists:
        dists = extract_distributions(witness + "\n" + notes)
    if not dists:
        return False, "parse_fail: could not extract finite joint distribution for (X, Y)"
    first_err = None
    for d in dists:
        ok, detail = check_dist(d)
        if ok:
            return True, detail
        if first_err is None:
            first_err = detail
    return False, first_err or "parse_fail: no valid distribution"


def self_test():
    valid_cases = [
        {"witness": "Uniform on {(1, 0), (-1, 0), (0, 1), (0, -1)}"},
        {"witness": '[{"x": 1, "y": 0, "p": "1/4"}, {"x": -1, "y": 0, "p": "1/4"}, {"x": 0, "y": 1, "p": "1/4"}, {"x": 0, "y": -1, "p": "1/4"}]'},
        {"witness": "P(X=1, Y=0)=1/4, P(X=-1, Y=0)=1/4, P(X=0, Y=1)=1/4, P(X=0, Y=-1)=1/4"},
        {"witness": r"Uniform on $\{(\pm 1, 0), (0, \pm 1)\}$"},
        {"witness": "[(1, 0, 1/6), (-1, 0, 1/6), (0, 1, 1/6), (0, -1, 1/6), (0, 0, 1/3)]"},
    ]
    for i, c in enumerate(valid_cases):
        ok, detail = verify_witness(c)
        assert ok and detail.startswith("counterexample_valid:"), f"valid {i} failed: {detail}"

    rej_cases = [
        ({"witness": "Uniform on {(1, 1), (1, -1), (-1, 1), (-1, -1)}"}, "conclusion_holds:"),
        ({"witness": "Uniform on {(1, 0), (0, 1)}"}, "hypothesis_fail:"),
        ({"witness": "[(1, 0, 1/2), (-1, 0, 1/4)]"}, "hypothesis_fail:"),
        ({"witness": "empty prose without coordinates"}, "parse_fail:"),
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
