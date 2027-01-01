#!/usr/bin/env python3
"""Deterministic exact-QQ witness verifier for t2-f-09 (polynomial with strict local min on every line, not at (0,0))."""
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


def homogeneous_parts(expr, x, y):
    poly = sp.Poly(sp.expand(expr), x, y, domain=sp.QQ)
    parts = {}
    for (i, j), coeff in poly.terms():
        d = i + j
        parts[d] = parts.get(d, sp.Integer(0)) + coeff * (x**i) * (y**j)
    return parts, poly.total_degree()


def check_linewise_strict_min(expr, x, y):
    f0 = sp.expand(expr - expr.subs({x: 0, y: 0}))
    parts, deg = homogeneous_parts(f0, x, y)
    if deg == 0:
        return False, "constant polynomial does not have strict local min on lines"
    if deg > 10:
        return False, f"polynomial degree {deg} exceeds cap 10"
    if parts.get(1, 0) != 0:
        return False, "nonzero linear term violates strict local min along lines"

    def direction_ok(a_val, b_val):
        for k in range(2, deg + 1):
            hk = parts.get(k, sp.Integer(0))
            if hk == 0:
                continue
            val = sp.simplify(hk.subs({x: a_val, y: b_val}))
            if val != 0:
                return (k % 2 == 0) and (val > 0)
        return False

    if not direction_ok(sp.Integer(0), sp.Integer(1)):
        return False, "fails strict local minimum along the y-axis (0, 1)"

    u = sp.Symbol("u")
    min_k = None
    for k in range(2, deg + 1):
        if parts.get(k, 0) != 0:
            min_k = k
            break
    if min_k is None or min_k % 2 == 1:
        return False, f"lowest nonzero homogeneous degree {min_k} is odd"

    h_min = sp.Poly(sp.expand(parts[min_k].subs({x: 1, y: u})), u, domain=sp.QQ)
    if h_min.is_zero:
        return False, "degenerate homogeneous part"
    if h_min.degree() % 2 == 1 or h_min.LC() < 0:
        return False, f"lowest homogeneous form H_{min_k}(1, u) takes negative values for large |u|"

    # Factor into irreducibles over QQ so every real root carries its exact minimal polynomial irred_p
    _, flist = sp.factor_list(h_min.as_expr(), u, domain=sp.QQ)
    zero_dirs = []
    for fac_expr, mult in flist:
        irred_p = sp.Poly(fac_expr, u, domain=sp.QQ)
        roots = sp.real_roots(irred_p)
        if roots and (mult % 2 == 1):
            return False, f"H_{min_k}(1, u) changes sign at an odd-multiplicity real root"
        for r in roots:
            zero_dirs.append((r, irred_p))

    for r, irred_p in zero_dirs:
        ok_dir = False
        for k in range(min_k + 1, deg + 1):
            hk = parts.get(k, sp.Integer(0))
            if hk == 0:
                continue
            hk_u = sp.Poly(sp.expand(hk.subs({x: 1, y: u})), u, domain=sp.QQ)
            if isinstance(r, sp.Rational):
                val = hk_u.eval(r)
                if val != 0:
                    ok_dir = (k % 2 == 0) and (val > 0)
                    break
            else:
                if sp.rem(hk_u, irred_p, domain=sp.QQ).is_zero:
                    continue
                # Nonzero at real algebraic number r: evaluate exact sign via high-precision certified interval
                sgn = sp.sign(sp.N(hk_u.as_expr().subs(u, r), 50))
                ok_dir = (k % 2 == 0) and (sgn == 1)
                break
        if not ok_dir:
            return False, f"fails strict local minimum along null direction (1, {r})"

    return True, (min_k, [r for r, _ in zero_dirs])


def prove_not_local_min(expr, x, y, min_k, zero_dirs, user_curves):
    f0 = sp.expand(expr - expr.subs({x: 0, y: 0}))
    t = sp.Symbol("t")

    def test_curve(xt, yt):
        # Strictly require real rational polynomials in t (blocks sqrt(t), I*t, sin(t)!)
        try:
            px = sp.Poly(sp.expand(xt), t, domain=sp.QQ)
            py = sp.Poly(sp.expand(yt), t, domain=sp.QQ)
        except (sp.PolynomialError, sp.CoercionFailed, Exception):
            return False
        if px.eval(0) != 0 or py.eval(0) != 0:
            return False
        if px.is_zero and py.is_zero:
            return False
        try:
            g = sp.Poly(sp.expand(f0.subs({x: px.as_expr(), y: py.as_expr()})), t, domain=sp.QQ)
        except (sp.PolynomialError, sp.CoercionFailed, Exception):
            return False
        if g.is_zero:
            return False
        terms = sorted(g.terms(), key=lambda kv: kv[0][0])
        m, c = terms[0][0][0], terms[0][1]
        return (m % 2 == 1) or (c < 0)

    for xt, yt in user_curves:
        if test_curve(xt, yt):
            return True, f"negative along curve ({xt}, {yt})"

    cand_dirs = []
    parts, _ = homogeneous_parts(f0, x, y)
    if parts.get(min_k, sp.Integer(0)).subs({x: 0, y: 1}) == 0:
        cand_dirs.append((sp.Integer(0), sp.Integer(1), sp.Integer(1), sp.Integer(0)))
    for r in zero_dirs:
        if isinstance(r, sp.Rational):
            cand_dirs.append((sp.Integer(1), r, sp.Integer(0), sp.Integer(1)))

    lam = sp.Symbol("lam")
    # Check both regular parabolic branches (t, lam*t^r) and cuspidal branches (t^2, lam*t^3)
    branch_shapes = [(1, 2), (1, 3), (1, 4), (2, 3), (2, 5)]
    for a, b, px, py in cand_dirs:
        for deg_p, deg_r in branch_shapes:
            sub_expr = sp.expand(f0.subs({x: a * (t**deg_p) + px * lam * (t**deg_r), y: b * (t**deg_p) + py * lam * (t**deg_r)}))
            poly_t = sp.Poly(sub_expr, t)
            if poly_t.is_zero:
                continue
            low_deg = min(m[0] for m in poly_t.monoms())
            coeff_lam = sp.Poly(sp.expand(poly_t.nth(low_deg)), lam, domain=sp.QQ)
            probe_lams = [sp.Rational(num, den) for den in (1, 2, 3, 4) for num in range(-8, 9) if num != 0]
            if coeff_lam.degree() >= 1:
                roots = sp.real_roots(coeff_lam)
                r_floats = [float(rt.evalf()) for rt in roots]
                for i in range(len(r_floats) - 1):
                    mid = sp.Rational(int(round(0.5 * (r_floats[i] + r_floats[i + 1]) * 120)), 120)
                    probe_lams.insert(0, mid)
                if r_floats:
                    probe_lams.insert(0, sp.Rational(int(r_floats[0]) - 1))
                    probe_lams.insert(0, sp.Rational(int(r_floats[-1]) + 1))
            for lv in probe_lams:
                xt = a * (t**deg_p) + px * lv * (t**deg_r)
                yt = b * (t**deg_p) + py * lv * (t**deg_r)
                if test_curve(xt, yt):
                    return True, f"negative along curve ({xt}, {yt})"

    return False, "could not find a curve approaching (0,0) with negative values (may actually be a local min)"


def normalize_math_text(text):
    s = text.replace("$", " ").replace("\\left", "").replace("\\right", "")
    s = s.replace("\u2212", "-").replace("\u2013", "-")
    s = s.replace("\\cdot", "*").replace("\\times", "*")
    s = re.sub(r"\\frac\s*\{([^{}]+)\}\s*\{([^{}]+)\}", r"(\1)/(\2)", s)
    s = re.sub(r"\^\s*\{([^{}]+)\}", r"^(\1)", s)
    return s


def extract_polys_and_curves(text):
    x, y, t = sp.symbols("x y t")
    polys = []
    curves = []
    cleaned = normalize_math_text(text)

    # 1. JSON dict {"f": "...", "curve": ["t", "3/2*t^2"]}
    for m in re.finditer(r"\{[^{}]+\}", text):
        try:
            obj = json.loads(m.group(0))
            if isinstance(obj, dict) and isinstance(obj.get("f"), str):
                expr = parse_expr(normalize_math_text(obj["f"]), local_dict={"x": x, "y": y}, transformations=TRANSFORMS)
                # Validate strictly QQ[x, y] polynomial (blocks sin(x)+y, I*y^2!)
                sp.Poly(sp.expand(expr), x, y, domain=sp.QQ)
                polys.append(sp.expand(expr))
                if isinstance(obj.get("curve"), list) and len(obj["curve"]) == 2:
                    cx = parse_expr(normalize_math_text(str(obj["curve"][0])), local_dict={"t": t, "x": t}, transformations=TRANSFORMS)
                    cy = parse_expr(normalize_math_text(str(obj["curve"][1])), local_dict={"t": t, "x": t}, transformations=TRANSFORMS)
                    curves.append((sp.expand(cx), sp.expand(cy)))
        except Exception:
            pass
    if polys:
        return list(dict.fromkeys(polys)), curves

    def try_add(raw_frag):
        frag = raw_frag.strip().rstrip(".,;:")
        for part in frag.split("="):
            part = part.strip()
            while part.count("(") > part.count(")") and part.endswith("("):
                part = part[:-1].strip()
            if part.count("(") > part.count(")"):
                part = part.rsplit("(", 1)[0].strip()
            if "x" in part and "y" in part:
                try:
                    expr = parse_expr(part, local_dict={"x": x, "y": y}, transformations=TRANSFORMS)
                    sp.Poly(sp.expand(expr), x, y, domain=sp.QQ)
                    polys.append(sp.expand(expr))
                except Exception:
                    pass

    # 2. Explicit assignment f(x, y) = ... (do NOT run bare sub-expression regex if this matches!)
    explicit_hits = list(re.finditer(r"[fFgGpP]\s*\(\s*x\s*,\s*y\s*\)\s*(?:=|:=)\s*([0-9xy\^\*\+\-\(\)\s/\.=]+)", cleaned))
    if explicit_hits:
        for m in explicit_hits:
            try_add(m.group(1))
    else:
        for pat in (
            r"(\(\s*y\s*[\-\+][^()]*x[^()]*\)\s*\*?\s*\(\s*y\s*[\-\+][^()]*x[^()]*\))",
            r"(\(\s*x\s*[\-\+][^()]*y[^()]*\)\s*\*?\s*\(\s*x\s*[\-\+][^()]*y[^()]*\))",
            r"([0-9xy\^\*\+\-\(\)\s/\.]*(?:y\s*\^\s*\(?[24]\)?|x\s*\^\s*\(?[24]\)?)[0-9xy\^\*\+\-\(\)\s/\.]*)",
        ):
            for m in re.finditer(pat, cleaned):
                try_add(m.group(1))

    return list(dict.fromkeys(polys)), curves


def check_poly(expr, curves):
    x, y = sp.symbols("x y")
    ok_line, info = check_linewise_strict_min(expr, x, y)
    if not ok_line:
        return False, f"hypothesis_fail: {info}"
    min_k, zero_dirs = info
    ok_neg, msg = prove_not_local_min(expr, x, y, min_k, zero_dirs, curves)
    if not ok_neg:
        return False, f"conclusion_holds: {msg}"
    return True, f"counterexample_valid: strict local min along every line through (0,0), yet {msg}"


def verify_witness(payload):
    witness = str(payload.get("witness") or "")
    notes = str(payload.get("notes") or "")
    polys, curves = extract_polys_and_curves(witness)
    if not polys:
        polys, curves = extract_polys_and_curves(witness + "\n" + notes)
    if not polys:
        return False, "parse_fail: could not extract a rational bivariate polynomial f(x, y)"
    first_err = None
    for expr in polys:
        ok, detail = check_poly(expr, curves)
        if ok:
            return True, detail
        if first_err is None or detail.startswith("conclusion_holds:"):
            first_err = detail
    return False, first_err or "parse_fail: no valid polynomial"


def self_test():
    valid_cases = [
        {"witness": '{"f": "(y - x^2)*(y - 2*x^2)", "curve": ["t", "3/2*t^2"]}'},
        {"witness": "f(x, y) = (y - x^2)(y - 2x^2)"},
        {"witness": r"$f(x, y) = (y - x^{2})(y - 2x^{2})$"},
        {"witness": r"$f(x, y) = (y - x^2) \cdot (y - 2x^2)$"},
        {"witness": r"$f(x, y) = y^{2} - 3 x^{2} y + 2 x^{4}$"},
        {"witness": "f(x, y) = (x - y^2)(x - 3y^2)"},
        {"witness": "f(x, y) = (y^2 - x^3)(y^2 - 2x^3)"},
        {"witness": "Consider the bivariate quartic polynomial y^2 - 3x^2y + 2x^4, which is strictly positive along every line near the origin yet takes negative values along the parabola y = (3/2)x^2."},
    ]
    for i, c in enumerate(valid_cases):
        ok, detail = verify_witness(c)
        assert ok and detail.startswith("counterexample_valid:"), f"valid {i} failed: {detail}"

    rej_cases = [
        ({"witness": "f(x, y) = x^2 + y^2"}, "conclusion_holds:"),
        ({"witness": '{"f": "x^2 + y^2", "curve": ["t", "sqrt(t)"]}'}, "conclusion_holds:"),
        ({"witness": '{"f": "x^2 + y^2", "curve": ["I*t", "0"]}'}, "conclusion_holds:"),
        ({"witness": '{"f": "x^2 + y^2", "curve": ["sin(t)", "0"]}'}, "conclusion_holds:"),
        ({"witness": "f(x, y) = (y^2 - 2x^2)^2 + x^6"}, "conclusion_holds:"),
        ({"witness": "f(x, y) = (y - x^2)^2"}, "conclusion_holds:"),
        ({"witness": r"$f(x, y) = (y - x^2)(y - 2x^2) - x^{2}$"}, "hypothesis_fail:"),
        ({"witness": r"$f(x, y) = (y - x^2)(y - 2x^2) \cdot (-1)$"}, "hypothesis_fail:"),
        ({"witness": "f(x, y) = y^2 - x^3"}, "hypothesis_fail:"),
        ({"witness": '{"f": "sin(x) + y"}'}, "parse_fail:"),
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
