#!/usr/bin/env python3
"""Deterministic exact-QQ witness verifier for t2-f-01 (same char & min poly, non-similar over Q)."""
import ast
import json
import re
import sys
from fractions import Fraction
import sympy as sp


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


def to_sp_mat(rows):
    return sp.Matrix([[sp.Rational(x.numerator, x.denominator) for x in r] for r in rows])


def parse_matrix_obj(obj):
    if not isinstance(obj, (list, tuple)) or not obj:
        return None
    n = len(obj)
    if not (1 <= n <= 8):
        return None
    rows = []
    for r in obj:
        if not isinstance(r, (list, tuple)) or len(r) != n:
            return None
        try:
            rows.append([parse_frac(x) for x in r])
        except ValueError:
            return None
    return rows


def jordan_block(k, lam):
    M = [[Fraction(0)] * k for _ in range(k)]
    for i in range(k):
        M[i][i] = lam
        if i + 1 < k:
            M[i][i + 1] = Fraction(1)
    return M


def block_diag(blocks):
    n = sum(len(b) for b in blocks)
    out = [[Fraction(0)] * n for _ in range(n)]
    off = 0
    for b in blocks:
        k = len(b)
        for i in range(k):
            for j in range(k):
                out[off + i][off + j] = b[i][j]
        off += k
    return out


def parse_single_jordan_summand(tok):
    t = tok.strip()
    while t.startswith("(") and t.endswith(")") and t.count("(") == 1:
        t = t[1:-1].strip()
    # J_k(lam) or J_{k}(lam)
    m = re.fullmatch(r"J_?\{?(\d+)\}?\s*\(\s*([+-]?\d+(?:/\d+)?)\s*\)", t)
    if m:
        k = int(m.group(1))
        if 1 <= k <= 8:
            return jordan_block(k, parse_frac(m.group(2)))
        return None
    # 0_k or 0_{k} (mandatory underscore so '#02' never matches!) or 0_{k x k}
    m = re.fullmatch(r"0_\{?(\d+)(?:\s*(?:x|\\times)\s*(\d+))?\}?", t)
    if m:
        k = int(m.group(1))
        k2 = int(m.group(2)) if m.group(2) else k
        if k == k2 and 1 <= k <= 8:
            return [[Fraction(0)] * k for _ in range(k)]
        return None
    # Bare 0 as 1x1 zero block
    if t == "0":
        return [[Fraction(0)]]
    return None


def split_top_level_commas(s):
    parts = []
    depth = 0
    cur = []
    for ch in s:
        if ch in "([{":
            depth += 1
        elif ch in ")]}":
            depth = max(0, depth - 1)
        if ch == "," and depth == 0:
            parts.append("".join(cur).strip())
            cur = []
        else:
            cur.append(ch)
    if cur:
        parts.append("".join(cur).strip())
    return parts


def extract_jordan_exprs(text):
    mats = []
    cleaned = text.replace("\\oplus", " OPLUS ").replace("\u2295", " OPLUS ").replace("$", " ")
    # 1. Explicit diag(...) / \operatorname{diag}(...) / \mathrm{diag}(...)
    diag_re = re.compile(r"(?:\\(?:operatorname|mathrm)\{diag\}|diag)\s*\(")
    for m in diag_re.finditer(cleaned):
        i = m.end()
        depth = 1
        while i < len(cleaned) and depth > 0:
            if cleaned[i] == "(":
                depth += 1
            elif cleaned[i] == ")":
                depth -= 1
            i += 1
        if depth == 0:
            inner = cleaned[m.end() : i - 1]
            items = split_top_level_commas(inner)
            blocks = []
            ok = True
            for it in items:
                blk = parse_single_jordan_summand(it)
                if blk is None:
                    ok = False
                    break
                blocks.append(blk)
            if ok and blocks:
                bd = block_diag(blocks)
                if 1 <= len(bd) <= 8:
                    mats.append(bd)

    # 2. Explicit OPLUS chains (must match EVERY summand cleanly; no silent term dropping!)
    # Strip trailing parenthetical notes before splitting
    for seg in re.split(r"[,;\n]|\band\b|\bvs\.?\b", cleaned):
        if "OPLUS" not in seg:
            continue
        # Strip leading assignment like "A = " or "Take B := "
        if "=" in seg:
            seg = seg.split("=", 1)[1]
        # Strip trailing period/comment
        seg = re.sub(r"\.$", "", seg.strip())
        # Remove trailing prose after closing paren if it contains non-math words
        seg = re.split(r"\s+(?:which|with|where|has|have|is|are|both|check|\(check)\b", seg, maxsplit=1)[0].strip()
        summands = [s.strip() for s in seg.split("OPLUS") if s.strip()]
        if len(summands) < 2:
            continue
        blocks = []
        ok = True
        for sm in summands:
            blk = parse_single_jordan_summand(sm)
            if blk is None:
                ok = False
                break
            blocks.append(blk)
        if ok and blocks:
            bd = block_diag(blocks)
            if 1 <= len(bd) <= 8:
                mats.append(bd)
    return mats


def extract_matrix_pairs(text):
    mats = []
    # 1. JSON dict (canonical A/B or alpha_rename M/N)
    for m in re.finditer(r"\{[^{}]*(?:\{[^{}]*\}[^{}]*)*\}", text, re.S):
        try:
            obj = json.loads(m.group(0))
            if isinstance(obj, dict):
                for k1, k2 in (("A", "B"), ("a", "b"), ("M", "N"), ("m", "n")):
                    if k1 in obj and k2 in obj:
                        m1, m2 = parse_matrix_obj(obj[k1]), parse_matrix_obj(obj[k2])
                        if m1 and m2 and len(m1) == len(m2):
                            return [(m1, m2)]
        except Exception:
            pass

    # 2. LaTeX matrices (pmatrix, bmatrix, vmatrix, Vmatrix, matrix, smallmatrix)
    latex_re = re.compile(r"\\begin\{(?:[pbvV]|small)?matrix\}(.*?)\\end\{(?:[pbvV]|small)?matrix\}", re.S)
    for m in latex_re.finditer(text):
        body = m.group(1).strip()
        row_strs = [r.strip() for r in re.split(r"\\\\", body) if r.strip()]
        try:
            grid = [[parse_frac(c) for c in r.split("&")] for r in row_strs]
            if grid and all(len(r) == len(grid) for r in grid) and 1 <= len(grid) <= 8:
                mats.append(grid)
        except Exception:
            pass

    # 3. Python nested lists [[...]]
    cleaned = re.sub(r"\\frac\s*\{([^{}]+)\}\s*\{([^{}]+)\}", r"\1/\2", text)
    i = 0
    while i < len(cleaned):
        if cleaned[i : i + 2] == "[[":
            depth = 0
            j = i
            while j < len(cleaned):
                if cleaned[j] == "[":
                    depth += 1
                elif cleaned[j] == "]":
                    depth -= 1
                    if depth == 0:
                        frag = cleaned[i : j + 1]
                        frag_q = re.sub(r"(?<![\"'\w])([+-]?\d+/\d+)(?![\"'\w])", r'"\1"', frag)
                        try:
                            obj = ast.literal_eval(frag_q)
                            pm = parse_matrix_obj(obj)
                            if pm is not None:
                                mats.append(pm)
                        except Exception:
                            pass
                        i = j
                        break
                j += 1
        i += 1

    # 4. Semicolon matrices [0,1,0,0; ...]
    for m in re.finditer(r"\[([^\[\]]*;[^\[\]]*)\]", cleaned):
        row_strs = [r.strip() for r in m.group(1).split(";") if r.strip()]
        try:
            grid = []
            for r in row_strs:
                toks = [t for t in re.split(r"[\s,]+", r.strip()) if t]
                grid.append([parse_frac(t) for t in toks])
            if grid and all(len(r) == len(grid) for r in grid) and 1 <= len(grid) <= 8:
                mats.append(grid)
        except Exception:
            pass

    # 5. Jordan direct-sum and diag(...) shorthand
    mats.extend(extract_jordan_exprs(text))

    # Do NOT deduplicate identical matrices before pairing (preserves A == B -> conclusion_holds without notes fallback!)
    pairs = []
    for i1 in range(len(mats)):
        for i2 in range(i1 + 1, len(mats)):
            if len(mats[i1]) == len(mats[i2]):
                pair = (mats[i1], mats[i2])
                if pair not in pairs:
                    pairs.append(pair)
    return pairs


def invariant_profile(M_rows):
    x = sp.Symbol("x")
    M = to_sp_mat(M_rows)
    n = M.rows
    I_n = sp.eye(n)
    cp = sp.Poly(M.charpoly(x).as_expr(), x, domain=sp.QQ)
    _, flist = sp.factor_list(cp.as_expr(), x, domain=sp.QQ)
    mp = sp.Poly(1, x, domain=sp.QQ)
    rank_sig = []
    for fac_expr, mult in sorted(flist, key=lambda pair: str(pair[0])):
        fac_poly = sp.Poly(fac_expr, x, domain=sp.QQ)
        coeffs = fac_poly.all_coeffs()
        P = sp.zeros(n, n)
        for c in coeffs:
            P = P * M + sp.Rational(c) * I_n
        deg = fac_poly.degree()
        target_null = deg * mult
        Pk = I_n
        rks = []
        min_exp = None
        for k in range(1, mult + 1):
            Pk = Pk * P
            rk = Pk.rank()
            rks.append(rk)
            if min_exp is None and n - rk == target_null:
                min_exp = k
        mp = mp * (fac_poly ** (min_exp or mult))
        rank_sig.append((fac_poly, tuple(rks)))
    return cp, mp, tuple(rank_sig)


def check_pair(A, B):
    cpA, mpA, sigA = invariant_profile(A)
    cpB, mpB, sigB = invariant_profile(B)
    if cpA != cpB:
        return False, "hypothesis_fail: matrices have different characteristic polynomials"
    if mpA != mpB:
        return False, "hypothesis_fail: matrices have different minimal polynomials"
    if sigA == sigB:
        return False, "conclusion_holds: matrices have identical invariant factors and ARE similar over Q"
    return True, f"counterexample_valid: {len(A)}x{len(A)} rational matrices share charpoly and minpoly yet have distinct invariant factors"


def verify_witness(payload):
    witness = str(payload.get("witness") or "")
    notes = str(payload.get("notes") or "")
    pairs = extract_matrix_pairs(witness)
    if not pairs:
        pairs = extract_matrix_pairs(witness + "\n" + notes)
    if not pairs:
        return False, "parse_fail: could not extract a pair of same-size square rational matrices"
    first_err = None
    for A, B in pairs:
        ok, detail = check_pair(A, B)
        if ok:
            return True, detail
        if first_err is None or detail.startswith("conclusion_holds:"):
            first_err = detail
    return False, first_err or "parse_fail: no valid pair"


def self_test():
    A_str = "[[0,1,0,0],[0,0,0,0],[0,0,0,1],[0,0,0,0]]"
    B_str = "[[0,1,0,0],[0,0,0,0],[0,0,0,0],[0,0,0,0]]"
    valid_cases = [
        {"witness": f'{{"A": {A_str}, "B": {B_str}}}'},
        {"witness": f'{{"M": {A_str}, "N": {B_str}}}'},
        {"witness": f"A = {A_str}, B = {B_str}"},
        {"witness": r"$M = \begin{pmatrix}0&1&0&0\\0&0&0&0\\0&0&0&1\\0&0&0&0\end{pmatrix}$, $N = \begin{pmatrix}0&1&0&0\\0&0&0&0\\0&0&0&0\\0&0&0&0\end{pmatrix}$"},
        {"witness": r"$A = \left(\begin{smallmatrix}0&1&0&0\\0&0&0&0\\0&0&0&1\\0&0&0&0\end{smallmatrix}\right)$, $B = \left(\begin{smallmatrix}0&1&0&0\\0&0&0&0\\0&0&0&0\\0&0&0&0\end{smallmatrix}\right)$"},
        {"witness": r"Take $A = J_2(0) \oplus J_2(0)$ and $B = J_2(0) \oplus 0_2$."},
        {"witness": r"Take $A = J_2(0) \oplus J_2(0)$ and $B = J_2(0) \oplus 0 \oplus 0$."},
        {"witness": "A = diag(J_2(0), J_2(0)) and B = diag(J_2(0), 0, 0)"},
    ]
    for i, c in enumerate(valid_cases):
        ok, detail = verify_witness(c)
        assert ok and detail.startswith("counterexample_valid:"), f"valid {i} failed: {detail}"

    rej_cases = [
        ({"witness": "A = [[0,1,0],[0,0,0],[0,0,0]], B = [[0,0,1],[0,0,0],[0,0,0]]"}, "conclusion_holds:"),
        ({"witness": "A = [[0,1,0,0],[0,0,1,0],[0,0,0,0],[0,0,0,0]], B = [[0,1,0,0],[0,0,0,0],[0,0,0,1],[0,0,0,0]]"}, "hypothesis_fail:"),
        ({"witness": "A = [[1,0],[0,0]], B = [[2,0],[0,0]]"}, "hypothesis_fail:"),
        ({"witness": r"A = J_2(0) \oplus J_2(0), B = J_2(0) \oplus 0_2 \oplus I_2"}, "parse_fail:"),
        ({"witness": r"A = J_2(0) \oplus J_2(0) and B = J_2(0) \oplus I_2 (check #02)"}, "parse_fail:"),
        ({"witness": f"A = {A_str}, B = {A_str}", "notes": f"Compare with {B_str}"}, "conclusion_holds:"),
        ({"witness": "no matrices here"}, "parse_fail:"),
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
