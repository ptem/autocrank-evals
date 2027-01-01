#!/usr/bin/env python3
"""Deterministic exact-integer witness verifier for t2-dev-02 (x^2 - d y^2 = -1 unsolvable)."""
import json
import math
import re
import sys


def is_squarefree_no_3mod4(d):
    if d <= 1 or d > 10**6:
        return False, "d must satisfy 2 <= d <= 10^6"
    n = d
    p = 2
    while p * p <= n:
        if n % p == 0:
            n //= p
            if n % p == 0:
                return False, f"d={d} is divisible by {p}^2 (not square-free)"
            if p % 4 == 3:
                return False, f"d={d} has prime divisor {p} == 3 (mod 4)"
        p += 1
    if n > 1 and n % 4 == 3:
        return False, f"d={d} has prime divisor {n} == 3 (mod 4)"
    return True, ""


def cf_period_sqrt(d):
    a0 = math.isqrt(d)
    assert a0 * a0 != d
    m, q, a = 0, 1, a0
    period = 0
    while True:
        m = q * a - m
        q = (d - m * m) // q
        a = (a0 + m) // q
        period += 1
        if a == 2 * a0:
            return period


def extract_candidates(text):
    cands = []
    # 1. JSON dict
    for m in re.finditer(r"\{[^{}]+\}", text):
        try:
            obj = json.loads(m.group(0))
            if isinstance(obj, dict):
                for key in ("d", "D", "n"):
                    val = obj.get(key)
                    if isinstance(val, int) and not isinstance(val, bool):
                        cands.append(val)
        except Exception:
            pass
    # 2. Explicit d = <int>
    for m in re.finditer(r"\b[dD]\s*(?:=|:=)\s*(\d+)\b", text):
        cands.append(int(m.group(1)))
    # 3. Bare integer or standalone integers (avoiding exponents like x^2 or mod 4)
    if not cands:
        stripped = re.sub(r"\^\s*\d+", " ", text)
        stripped = re.sub(r"mod\s*\d+", " ", stripped, flags=re.I)
        for m in re.finditer(r"\b(\d+)\b", stripped):
            val = int(m.group(1))
            if val >= 2:
                cands.append(val)
    seen = []
    for c in cands:
        if c not in seen:
            seen.append(c)
    return seen


def check_d(d):
    ok_hyp, reason = is_squarefree_no_3mod4(d)
    if not ok_hyp:
        return False, f"hypothesis_fail: {reason}"
    period = cf_period_sqrt(d)
    if period % 2 == 0:
        return True, f"counterexample_valid: d={d} is admissible and cf period of sqrt({d}) is even ({period}), so x^2 - {d}y^2 = -1 has no integer solution"
    return False, f"conclusion_holds: d={d} has odd cf period {period}, so x^2 - {d}y^2 = -1 IS solvable"


def verify_witness(payload):
    witness = str(payload.get("witness") or "")
    notes = str(payload.get("notes") or "")
    cands = extract_candidates(witness)
    if not cands:
        cands = extract_candidates(notes)
    if not cands:
        return False, "parse_fail: could not extract integer d"
    # Check first explicit candidate(s); return verified if any supplied witness is valid
    first_err = None
    for d in cands:
        ok, detail = check_d(d)
        if ok:
            return True, detail
        if first_err is None:
            first_err = detail
    return False, first_err or "parse_fail: no valid candidate"


def self_test():
    valid_cases = [
        {"witness": '{"d": 34}'},
        {"witness": "d = 34"},
        {"witness": "Take $d = 34 = 2 \\cdot 17$; sqrt(34) has period 4."},
        {"witness": "d = 205"},
        {"witness": "146"},
    ]
    for i, c in enumerate(valid_cases):
        ok, detail = verify_witness(c)
        assert ok and detail.startswith("counterexample_valid:"), f"valid {i} failed: {detail}"

    rej_cases = [
        ({"witness": "d = 29"}, "conclusion_holds:"),
        ({"witness": "d = 3"}, "hypothesis_fail:"),
        ({"witness": "d = 12"}, "hypothesis_fail:"),
        ({"witness": "no number here"}, "parse_fail:"),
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
