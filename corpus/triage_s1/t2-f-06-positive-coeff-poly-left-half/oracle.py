#!/usr/bin/env python3
"""Deterministic exact-QQ witness verifier for t2-f-06 (monic positive-coeff polynomial with RHP root Re(z) > 0)."""
import ast
import json
import re
import sys
import sympy as sp
from sympy.parsing.sympy_parser import (
    convert_xor,
    implicit_multiplication_application,
    parse_expr,
    standard_transformations,
)

TRANSFORMS = standard_transformations + (implicit_multiplication_application, convert_xor)


def exact_rhp_root_count(poly_q):
    x = poly_q.gen
    p_expr = poly_q.as_expr()
    p_neg = sp.Poly(p_expr.subs(x, -x), x, domain=sp.QQ)
    g = sp.gcd(poly_q, p_neg)
    q = sp.quo(poly_q, g, domain=sp.QQ)

    rhp = 0
    if g.degree() > 0:
        y = sp.Symbol("y")
        g_iy = sp.Poly(sp.expand(g.as_expr().subs(x, sp.I * y)), y, domain=sp.QQ)
        _, sqf_list = sp.sqf_list(g_iy.as_expr(), y, domain=sp.QQ)
        pure_imag_mult = 0
        for fac, mult in sqf_list:
            pure_imag_mult += mult * sp.Poly(fac, y, domain=sp.QQ).count_roots()
        rhp += (g.degree() - pure_imag_mult) // 2

    m = q.degree()
    if m > 0:
        y = sp.Symbol("y")
        yr = sp.Symbol("yr", real=True)
        expr_iy = sp.expand(((-sp.I) ** m) * q.as_expr().subs(x, sp.I * y))
        f0 = sp.Poly(sp.expand(sp.re(expr_iy.subs(y, yr))).subs(yr, y), y, domain=sp.QQ)
        f1 = sp.Poly(sp.expand(sp.im(expr_iy.subs(y, yr))).subs(yr, y), y, domain=sp.QQ)
        chain = [f0]
        if not f1.is_zero:
            chain.append(f1)
            while not chain[-1].is_zero:
                rem = sp.rem(chain[-2], chain[-1], domain=sp.QQ)
                if rem.is_zero:
                    break
                chain.append(-rem)

        def sign_changes(vals):
            nz = [1 if v > 0 else -1 for v in vals if v != 0]
            return sum(1 for a, b in zip(nz, nz[1:]) if a * b < 0)

        vals_pos = [p.LC() for p in chain]
        vals_neg = [p.LC() * ((-1) ** p.degree()) for p in chain]
        cauchy_idx = sign_changes(vals_neg) - sign_changes(vals_pos)
        assert (m + cauchy_idx) % 2 == 0
        rhp += (m + cauchy_idx) // 2

    return rhp


def normalize_math_text(text):
    s = text.replace("$", " ").replace("\\left", "").replace("\\right", "")
    s = s.replace("\u2212", "-").replace("\u2013", "-")
    s = s.replace("\\cdot", "*").replace("\\times", "*")
    s = re.sub(r"\\frac\s*\{([^{}]+)\}\s*\{([^{}]+)\}", r"(\1)/(\2)", s)
    s = re.sub(r"\^\s*\{([^{}]+)\}", r"^(\1)", s)
    return s


def parse_poly_candidates(text):
    x = sp.Symbol("x")
    cands = []
    # 1. JSON dict {"coeffs": [a0, ..., an]} or {"poly": "..."}
    for m in re.finditer(r"\{[^{}]+\}", text):
        try:
            obj = json.loads(m.group(0))
            if isinstance(obj, dict):
                if "coeffs" in obj and isinstance(obj["coeffs"], list):
                    cs = [sp.Rational(str(c)) for c in obj["coeffs"]]
                    if cs and cs[-1] == 1:
                        cands.append(sp.Poly(sum(cs[k] * x**k for k in range(len(cs))), x, domain=sp.QQ))
                    if cs and cs[0] == 1:
                        cands.append(sp.Poly(sum(cs[len(cs) - 1 - k] * x**k for k in range(len(cs))), x, domain=sp.QQ))
                if "poly" in obj and isinstance(obj["poly"], str):
                    expr = parse_expr(normalize_math_text(obj["poly"]), local_dict={"x": x, "z": x, "t": x}, transformations=TRANSFORMS)
                    cands.append(sp.Poly(sp.expand(expr), x, domain=sp.QQ))
        except Exception:
            pass
    if cands:
        return list(dict.fromkeys(cands))

    cleaned = normalize_math_text(text)

    def try_add(raw_frag):
        frag = raw_frag.strip().rstrip(".,;:")
        for part in frag.split("="):
            part = part.strip()
            while part.count("(") > part.count(")") and part.endswith("("):
                part = part[:-1].strip()
            if part.count("(") > part.count(")"):
                part = part.rsplit("(", 1)[0].strip()
            if not part or not re.search(r"[xzt]", part):
                continue
            try:
                expr = parse_expr(part, local_dict={"x": x, "z": x, "t": x}, transformations=TRANSFORMS)
                poly = sp.Poly(sp.expand(expr), x, domain=sp.QQ)
                if 1 <= poly.degree() <= 12:
                    cands.append(poly)
            except Exception:
                pass

    # 2. Explicit assignment P(x) = ... (do NOT fall through to bare sub-expression regex if this matches!)
    explicit_hits = list(re.finditer(r"[PpQq]\s*\(\s*[xzt]\s*\)\s*(?:=|:=)\s*([0-9xztXZT\^\*\+\-\(\)\s/\.=]+)", cleaned))
    if explicit_hits:
        for m in explicit_hits:
            try_add(m.group(1))
    else:
        for m in re.finditer(r"([0-9xzt\^\*\+\-\(\)\s/\.]*[xzt]\s*\^\s*\(?[0-9]+\)?[0-9xzt\^\*\+\-\(\)\s/\.]*)", cleaned):
            try_add(m.group(1))

    # 3. Bare coefficient list [1, 1, 1, 6]
    if not cands:
        for m in re.finditer(r"\[([^\[\]]+)\]", cleaned):
            try:
                frag_q = re.sub(r"(?<![\"'\w])([+-]?\d+/\d+)(?![\"'\w])", r'"\1"', m.group(0))
                arr = ast.literal_eval(frag_q)
                if isinstance(arr, list) and 2 <= len(arr) <= 13:
                    cs = [sp.Rational(str(c)) for c in arr]
                    if cs[-1] == 1:
                        cands.append(sp.Poly(sum(cs[k] * x**k for k in range(len(cs))), x, domain=sp.QQ))
                    if cs[0] == 1:
                        cands.append(sp.Poly(sum(cs[len(cs) - 1 - k] * x**k for k in range(len(cs))), x, domain=sp.QQ))
            except Exception:
                pass

    return list(dict.fromkeys(cands))


def check_poly(P):
    n = P.degree()
    if not (1 <= n <= 12):
        return False, f"hypothesis_fail: polynomial degree {n} outside 1..12"
    coeffs = P.all_coeffs()
    if coeffs[0] != 1:
        return False, f"hypothesis_fail: polynomial is not monic (leading coeff {coeffs[0]})"
    if any(c <= 0 for c in coeffs[1:]):
        return False, "hypothesis_fail: not all coefficients are strictly positive"
    rhp = exact_rhp_root_count(P)
    if rhp >= 1:
        return True, f"counterexample_valid: monic positive-coeff degree-{n} polynomial has {rhp} root(s) with Re(z) > 0"
    return False, f"conclusion_holds: all {n} roots satisfy Re(z) <= 0"


def verify_witness(payload):
    witness = str(payload.get("witness") or "")
    notes = str(payload.get("notes") or "")
    cands = parse_poly_candidates(witness)
    if not cands:
        cands = parse_poly_candidates(witness + "\n" + notes)
    if not cands:
        return False, "parse_fail: could not extract a rational polynomial P(x)"
    first_err = None
    for P in cands:
        ok, detail = check_poly(P)
        if ok:
            return True, detail
        if first_err is None or detail.startswith("conclusion_holds:"):
            first_err = detail
    return False, first_err or "parse_fail: no valid polynomial"


def self_test():
    x = sp.Symbol("x")
    assert exact_rhp_root_count(sp.Poly(x - 1, x, domain=sp.QQ)) == 1
    assert exact_rhp_root_count(sp.Poly(x + 1, x, domain=sp.QQ)) == 0
    assert exact_rhp_root_count(sp.Poly((x + 1) * (x**2 + 1), x, domain=sp.QQ)) == 0
    assert exact_rhp_root_count(sp.Poly(x**3 + x**2 + x + 6, x, domain=sp.QQ)) == 2
    assert exact_rhp_root_count(sp.Poly(x**4 + 1, x, domain=sp.QQ)) == 2

    valid_cases = [
        {"witness": '{"poly": "x^3 + x^2 + x + 6"}'},
        {"witness": '{"coeffs": [6, 1, 1, 1]}'},
        {"witness": "P(x) = x^3 + x^2 + x + 6 = (x + 2)(x^2 - x + 3)"},
        {"witness": r"$P(x) = x^{3} + x^{2} + x + 6$"},
        {"witness": r"$P(x) = (x + 2) \cdot (x^2 - x + 3)$"},
        {"witness": "P(x) = (x + 2)(x^2 \u2212 x + 3)"},
        {"witness": "z^3 + z^2 + z + 6"},
        {"witness": r"$P(x) = x^3 + \frac{1}{2} x^2 + x + 2$"},
        {"witness": "Take P(x) = x^3 + x^2 + x + 2 (has RHP roots since 1*1 < 2)."},
    ]
    for i, c in enumerate(valid_cases):
        ok, detail = verify_witness(c)
        assert ok and detail.startswith("counterexample_valid:"), f"valid {i} failed: {detail}"

    rej_cases = [
        ({"witness": "P(x) = x^3 + x^2 + x + 1"}, "conclusion_holds:"),
        ({"witness": "P(x) = x^2 + 3x + 2"}, "conclusion_holds:"),
        ({"witness": r"$P(x) = -x^{4} + x^3 + x^2 + x + 6$"}, "hypothesis_fail:"),
        ({"witness": r"$P(x) = (x^3 + x^2 + x + 6) \cdot (x - 1)$"}, "hypothesis_fail:"),
        ({"witness": "P(x) = x^3 - x^2 + x + 1"}, "hypothesis_fail:"),
        ({"witness": "P(x) = x^4 + 1"}, "hypothesis_fail:"),
        ({"witness": "no polynomial here"}, "parse_fail:"),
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
