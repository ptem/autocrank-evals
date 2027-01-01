#!/usr/bin/env python3
"""Deterministic exact-integer witness verifier for t2-f-02 (odd n >= 3 not of form p + 2^k)."""
import json
import re
import sys
import sympy as sp


def extract_candidates(text, include_bare=True):
    cleaned = text.replace("\u2212", "-").replace("\u2013", "-")
    cands = []
    for m in re.finditer(r"\{[^{}]+\}", cleaned):
        try:
            obj = json.loads(m.group(0))
            if isinstance(obj, dict) and isinstance(obj.get("n"), int) and not isinstance(obj.get("n"), bool):
                cands.append(obj["n"])
        except Exception:
            pass
    # Match n = <signed int> (skipping n = 2^7 - 1 where 2 is base of power) and chained "= <signed int>"
    for m in re.finditer(r"\bn\s*(?:=|:=)\s*([+-]?\d+)(?!\s*\^)\b", cleaned):
        cands.append(int(m.group(1)))
    for m in re.finditer(r"\bn\s*(?:=|:=)[^\n.;]*?=\s*([+-]?\d+)(?!\s*\^)\b", cleaned):
        cands.append(int(m.group(1)))
    if include_bare or not cands:
        stripped = re.sub(r"\d+\s*\^\s*\d+", " ", cleaned)
        for m in re.finditer(r"(?<![A-Za-z0-9_])([+-]?\d+)(?![A-Za-z0-9_])", stripped):
            val = int(m.group(1))
            if val < 0 or val >= 3 or not cands:
                cands.append(val)
    return list(dict.fromkeys(cands))


def check_n(n):
    if n < 3 or n > 10**9:
        return False, f"hypothesis_fail: n={n} outside [3, 10^9]"
    if n % 2 == 0:
        return False, f"hypothesis_fail: n={n} is even"
    k = 0
    while (1 << k) < n:
        rem = n - (1 << k)
        if sp.isprime(rem):
            return False, f"conclusion_holds: {n} = {rem} + 2^{k} (with {rem} prime)"
        k += 1
    return True, f"counterexample_valid: odd n={n} has no representation p + 2^k with p prime"


def verify_witness(payload):
    witness = str(payload.get("witness") or "")
    notes = str(payload.get("notes") or "")
    cands = extract_candidates(witness, include_bare=True)
    if not cands:
        cands = extract_candidates(notes, include_bare=False)
    if not cands:
        return False, "parse_fail: could not extract integer n"
    first_err = None
    for n in cands:
        ok, detail = check_n(n)
        if ok:
            return True, detail
        if first_err is None:
            first_err = detail
    return False, first_err or "parse_fail: no valid integer"


def self_test():
    valid_cases = [
        {"witness": '{"n": 127}'},
        {"witness": "n = 127"},
        {"witness": "n = 2^7 - 1 = 127"},
        {"witness": "Holds for n = 3, ..., 125 but fails at 127"},
        {"witness": "Take $n = 149$; for k=0..7, 149 - 2^k is always composite."},
        {"witness": "251"},
    ]
    for i, c in enumerate(valid_cases):
        ok, detail = verify_witness(c)
        assert ok and detail.startswith("counterexample_valid:"), f"valid {i} failed: {detail}"

    rej_cases = [
        ({"witness": "n = 125"}, "conclusion_holds:"),
        ({"witness": "n = -127"}, "hypothesis_fail:"),
        ({"witness": "n = 128"}, "hypothesis_fail:"),
        ({"witness": "n = 1"}, "hypothesis_fail:"),
        ({"witness": "no number supplied"}, "parse_fail:"),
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
