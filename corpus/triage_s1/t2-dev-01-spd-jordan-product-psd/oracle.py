#!/usr/bin/env python3
"""Deterministic exact-rational witness verifier for t2-dev-01 (SPD A, B with AB+BA not PSD)."""
import ast
import json
import re
import sys
from fractions import Fraction
from itertools import combinations


def parse_frac(tok):
    if isinstance(tok, bool):
        raise ValueError("bool not allowed")
    if isinstance(tok, int):
        return Fraction(tok)
    if isinstance(tok, float):
        return Fraction(str(tok))
    s = str(tok).strip()
    s = re.sub(r"\\frac\s*\{([^{}]+)\}\s*\{([^{}]+)\}", r"(\1)/(\2)", s)
    s = s.replace("$", "").replace(" ", "")
    if re.fullmatch(r"[+-]?\d+(?:\.\d+)?", s):
        return Fraction(s)
    m = re.fullmatch(r"\(?([+-]?\d+)\)?/\(?([+-]?\d+)\)?", s)
    if m:
        return Fraction(int(m.group(1)), int(m.group(2)))
    raise ValueError(f"unsupported rational token {tok!r}")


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


def extract_matrices_from_text(text):
    mats = []
    # 1. Try JSON object or list
    for m in re.finditer(r"\{[^{}]*(?:\{[^{}]*\}[^{}]*)*\}", text, re.S):
        try:
            obj = json.loads(m.group(0))
            if isinstance(obj, dict):
                a = obj.get("A") or obj.get("a")
                b = obj.get("B") or obj.get("b")
                ma, mb = parse_matrix_obj(a), parse_matrix_obj(b)
                if ma and mb and len(ma) == len(mb):
                    return [(ma, mb)]
        except Exception:
            pass

    # 2. LaTeX \begin{pmatrix|bmatrix|matrix} ... \end{...}
    latex_re = re.compile(r"\\begin\{[pbvV]?matrix\}(.*?)\\end\{[pbvV]?matrix\}", re.S)
    for m in latex_re.finditer(text):
        body = m.group(1).strip()
        row_strs = [r.strip() for r in re.split(r"\\\\", body) if r.strip()]
        try:
            grid = [[parse_frac(c) for c in r.split("&")] for r in row_strs]
            if grid and all(len(r) == len(grid) for r in grid) and 1 <= len(grid) <= 8:
                mats.append(grid)
        except Exception:
            pass

    # 3. diag(a, b, ...) shorthand
    for m in re.finditer(r"(?:\\mathrm\{diag\}|\\operatorname\{diag\}|diag)\s*\(([^()]+)\)", text):
        parts = [p.strip() for p in m.group(1).split(",") if p.strip()]
        if 1 <= len(parts) <= 8:
            try:
                vals = [parse_frac(p) for p in parts]
                n = len(vals)
                mats.append([[vals[i] if i == j else Fraction(0) for j in range(n)] for i in range(n)])
            except Exception:
                pass

    # 4. Python nested lists [[...], [...]] (also handles np.array([[...]]))
    # Replace rational literals like 1/2 inside brackets with strings so ast.literal_eval succeeds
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
                        # Quote bare fractions like 1/2 or -3/4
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

    # 5. MATLAB / semicolon matrices [1, 0; 0, 9] or [1 0; 0 9]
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

    # Deduplicate while preserving order, then emit all same-size pairs (A, B)
    uniq = []
    for mat in mats:
        if mat not in uniq:
            uniq.append(mat)
    pairs = []
    for idx1 in range(len(uniq)):
        for idx2 in range(idx1 + 1, len(uniq)):
            if len(uniq[idx1]) == len(uniq[idx2]):
                pairs.append((uniq[idx1], uniq[idx2]))
    return pairs


def det_exact(M):
    n = len(M)
    A = [row[:] for row in M]
    det = Fraction(1)
    for col in range(n):
        piv = None
        for r in range(col, n):
            if A[r][col] != 0:
                piv = r
                break
        if piv is None:
            return Fraction(0)
        if piv != col:
            A[col], A[piv] = A[piv], A[col]
            det = -det
        pv = A[col][col]
        det *= pv
        for r in range(col + 1, n):
            if A[r][col] != 0:
                fac = A[r][col] / pv
                for c in range(col, n):
                    A[r][c] -= fac * A[col][c]
    return det


def submatrix(M, idxs):
    return [[M[i][j] for j in idxs] for i in idxs]


def is_symmetric(M):
    n = len(M)
    return all(M[i][j] == M[j][i] for i in range(n) for j in range(i + 1, n))


def is_strictly_pd(M):
    if not is_symmetric(M):
        return False
    n = len(M)
    return all(det_exact(submatrix(M, list(range(k)))) > 0 for k in range(1, n + 1))


def is_psd(M):
    if not is_symmetric(M):
        return False
    n = len(M)
    for k in range(1, n + 1):
        for idxs in combinations(range(n), k):
            if det_exact(submatrix(M, idxs)) < 0:
                return False
    return True


def matmul(A, B):
    n = len(A)
    return [[sum(A[i][k] * B[k][j] for k in range(n)) for j in range(n)] for i in range(n)]


def check_pair(A, B):
    if not is_symmetric(A) or not is_symmetric(B):
        return False, "hypothesis_fail: A and B must both be symmetric"
    if not is_strictly_pd(A):
        return False, "hypothesis_fail: matrix A is not strictly positive definite"
    if not is_strictly_pd(B):
        return False, "hypothesis_fail: matrix B is not strictly positive definite"
    AB = matmul(A, B)
    BA = matmul(B, A)
    n = len(A)
    S = [[AB[i][j] + BA[i][j] for j in range(n)] for i in range(n)]
    if not is_psd(S):
        return True, f"counterexample_valid: {n}x{n} SPD matrices have non-PSD AB+BA"
    return False, "conclusion_holds: AB+BA is positive semidefinite for the supplied matrices"


def verify_witness(payload):
    witness = str(payload.get("witness") or "")
    notes = str(payload.get("notes") or "")
    pairs = extract_matrices_from_text(witness)
    if not pairs:
        pairs = extract_matrices_from_text(witness + "\n" + notes)
    if not pairs:
        return False, "parse_fail: could not extract a pair of same-size square rational matrices A, B"
    last_reason = "hypothesis_fail: no valid pair"
    for A, B in pairs:
        ok, detail = check_pair(A, B)
        if ok:
            return True, detail
        # Prefer conclusion_holds over hypothesis_fail if an SPD pair was found
        if detail.startswith("conclusion_holds:") or last_reason.startswith("hypothesis_fail:"):
            last_reason = detail
    return False, last_reason


def self_test():
    # Valid formats (>= 5 variants)
    valid_cases = [
        {"witness": '{"A": [[1, 0], [0, 9]], "B": [[1, 1], [1, 2]]}'},
        {"witness": "A = [[1, 0], [0, 9]], B = [[1, 1], [1, 2]]"},
        {"witness": r"Take $A = \begin{pmatrix} 1 & 0 \\ 0 & 9 \end{pmatrix}$ and $B = \begin{pmatrix} 1 & 1 \\ 1 & 2 \end{pmatrix}$."},
        {"witness": "A = [1, 0; 0, 9], B = [1, 1; 1, 2]"},
        {"witness": "A = diag(1, 9), B = [[1, 1/2], [1/2, 1/2]]"},
        {"witness": "A = [[1, 0], [0, 10]], B = [[1.0, 0.9], [0.9, 1.0]]"},
    ]
    for i, case in enumerate(valid_cases):
        ok, detail = verify_witness(case)
        assert ok and detail.startswith("counterexample_valid:"), f"valid case {i} failed: {detail}"

    # Rejected payloads (>= 4 variants)
    rej_cases = [
        ({"witness": "A = [[1, 0], [0, 2]], B = [[3, 0], [0, 4]]"}, "conclusion_holds:"),
        ({"witness": "A = [[1, 0], [0, 0]], B = [[1, 1], [1, 1]]"}, "hypothesis_fail:"),
        ({"witness": "A = [[1, 2], [0, 1]], B = [[1, 0], [0, 1]]"}, "hypothesis_fail:"),
        ({"witness": "no matrices provided here"}, "parse_fail:"),
    ]
    for i, (case, prefix) in enumerate(rej_cases):
        ok, detail = verify_witness(case)
        assert (not ok) and detail.startswith(prefix), f"reject case {i} got ({ok}, {detail})"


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
