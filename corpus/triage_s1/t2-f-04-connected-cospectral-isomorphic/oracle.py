#!/usr/bin/env python3
"""Deterministic exact witness verifier for t2-f-04 (connected non-isomorphic graphs with identical adj charpoly)."""
import ast
import json
import re
import sys
import sympy as sp


def extract_balanced_block(text, start_idx):
    open_ch = text[start_idx]
    close_ch = {"[": "]", "{": "}", "(": ")"}.get(open_ch)
    if not close_ch:
        return None
    depth = 0
    for i in range(start_idx, len(text)):
        if text[i] == open_ch:
            depth += 1
        elif text[i] == close_ch:
            depth -= 1
            if depth == 0:
                return text[start_idx : i + 1]
    return None


def adj_from_edges(edges, n=None):
    verts = sorted({u for e in edges for u in e})
    if not verts:
        return None
    if n is None:
        if all(isinstance(v, int) and not isinstance(v, bool) for v in verts) and min(verts) in (0, 1) and max(verts) - min(verts) + 1 <= 10:
            base = min(verts)
            n = max(verts) - base + 1
            vmap = {base + i: i for i in range(n)}
        else:
            n = len(verts)
            vmap = {v: i for i, v in enumerate(verts)}
    else:
        base = 1 if (all(isinstance(v, int) and not isinstance(v, bool) for v in verts) and min(verts) == 1 and max(verts) == n) else 0
        vmap = {base + i: i for i in range(n)}
    if not (1 <= n <= 10):
        return None
    A = [[0] * n for _ in range(n)]
    for u, v in edges:
        if u not in vmap or v not in vmap:
            return None
        iu, iv = vmap[u], vmap[v]
        if iu == iv:
            return "self_loop"
        A[iu][iv] = 1
        A[iv][iu] = 1
    return A


def is_valid_adj(A):
    if A == "self_loop" or not isinstance(A, list) or not A:
        return False, "self-loop or invalid adjacency matrix"
    n = len(A)
    if not (1 <= n <= 10) or any(not isinstance(r, list) or len(r) != n for r in A):
        return False, "matrix size outside 1..10"
    for i in range(n):
        for j in range(n):
            v = A[i][j]
            if isinstance(v, bool) or v not in (0, 1):
                return False, "adjacency matrix must have integer 0/1 entries"
        if A[i][i] != 0:
            return False, "self-loop on diagonal"
        for j in range(n):
            if A[i][j] != A[j][i]:
                return False, "adjacency matrix must be symmetric"
    return True, ""


def is_connected(A):
    n = len(A)
    seen = {0}
    stack = [0]
    while stack:
        u = stack.pop()
        for v in range(n):
            if A[u][v] and v not in seen:
                seen.add(v)
                stack.append(v)
    return len(seen) == n


def charpoly_exact(A):
    x = sp.Symbol("x")
    return sp.Poly(sp.Matrix(A).charpoly(x).as_expr(), x, domain=sp.ZZ)


def are_isomorphic(A, B):
    n = len(A)
    degA = [sum(r) for r in A]
    degB = [sum(r) for r in B]
    if sorted(degA) != sorted(degB):
        return False
    mapping = [-1] * n
    used = [False] * n
    order = sorted(range(n), key=lambda u: -degA[u])

    def bt(pos):
        if pos == n:
            return True
        u = order[pos]
        du = degA[u]
        for v in range(n):
            if not used[v] and degB[v] == du:
                ok = True
                for prev in order[:pos]:
                    if A[u][prev] != B[v][mapping[prev]]:
                        ok = False
                        break
                if ok:
                    mapping[u] = v
                    used[v] = True
                    if bt(pos + 1):
                        return True
                    used[v] = False
                    mapping[u] = -1
        return False

    return bt(0)


def parse_json_graph(val, n_hint):
    if isinstance(val, dict) and "edges" in val and isinstance(val["edges"], list):
        return adj_from_edges([tuple(e) for e in val["edges"] if isinstance(e, list) and len(e) == 2], val.get("n") or val.get("m") or n_hint)
    if isinstance(val, list) and val and isinstance(val[0], list):
        if len(val) >= 3 and len(val) == len(val[0]) and all(isinstance(r, list) and len(r) == len(val) for r in val) and all((not isinstance(x, bool)) and x in (0, 1) for r in val for x in r):
            return val
        if all(isinstance(e, list) and len(e) == 2 and all(isinstance(x, int) and not isinstance(x, bool) for x in e) for e in val):
            return adj_from_edges([tuple(e) for e in val], n_hint)
        # Keep invalid boolean/malformed square matrices so is_valid_adj emits hypothesis_fail rather than crashing
        if len(val) == len(val[0]):
            return val
    return None


def extract_graph_pairs(text):
    graphs = []
    # 1. JSON dict
    for m in re.finditer(r"\{.*\}", text, re.S):
        try:
            obj = json.loads(m.group(0))
            if isinstance(obj, dict):
                n_hint = obj.get("n") if isinstance(obj.get("n"), int) else (obj.get("m") if isinstance(obj.get("m"), int) else None)
                for k1, k2 in (
                    ("G", "H"), ("G1", "G2"), ("G_1", "G_2"), ("g1", "g2"),
                    ("H1", "H2"), ("H_1", "H_2"), ("Gamma1", "Gamma2"), ("Gamma_1", "Gamma_2"),
                    ("A_G", "A_H"), ("M1", "M2"), ("M_1", "M_2"),
                ):
                    if k1 in obj and k2 in obj:
                        g1 = parse_json_graph(obj[k1], n_hint)
                        g2 = parse_json_graph(obj[k2], n_hint)
                        if g1 is not None and g2 is not None:
                            return [(g1, g2)]
        except Exception:
            pass

    # 2. LaTeX adjacency matrices
    latex_re = re.compile(r"\\begin\{(?:[pbvV]|small)?matrix\}(.*?)\\end\{(?:[pbvV]|small)?matrix\}", re.S)
    for m in latex_re.finditer(text):
        row_strs = [r.strip() for r in re.split(r"\\\\", m.group(1).strip()) if r.strip()]
        try:
            grid = [[int(c.strip()) for c in r.split("&")] for r in row_strs]
            if 3 <= len(grid) <= 10 and all(len(r) == len(grid) for r in grid):
                graphs.append(grid)
        except Exception:
            pass

    # 3. Python nested lists [[...]] (either 0/1 adjacency matrices OR lists of [u, v] edges)
    i = 0
    while i < len(text):
        if text[i : i + 2] == "[[":
            blk = extract_balanced_block(text, i)
            if blk:
                try:
                    obj = ast.literal_eval(blk)
                    if isinstance(obj, list) and obj and all(isinstance(r, (list, tuple)) for r in obj):
                        if 3 <= len(obj) <= 10 and all(len(r) == len(obj) and all((not isinstance(x, bool)) and x in (0, 1) for x in r) for r in obj):
                            graphs.append([list(r) for r in obj])
                        elif all(len(r) == 2 and all(isinstance(x, int) and not isinstance(x, bool) for x in r) for r in obj):
                            g = adj_from_edges([tuple(r) for r in obj])
                            if g is not None:
                                graphs.append(g)
                except Exception:
                    pass
                i += len(blk)
                continue
        i += 1

    # 4. Balanced edge-set blocks: E(G) = {...}, G_1 = {...}, edges {(0,1),...}, edge set {...}, etc.
    cleaned = text.replace("\\{", "{").replace("\\}", "}").replace("$", "")
    lbl_pat = re.compile(
        r"(?:"
        r"(?:E\s*\(\s*(?:\\?Gamma_?\{?[12]\}?|[GH]_?\{?[12]?\}?)\s*\)|\\?Gamma_?\{?[12]\}?|[GH]_?\{?[12]?\}?)\s*(?:=|:=|:)"
        r"|\b(?:edge\s+sets?|edges?_?[12]?)\s*(?:=|:=|:)?"
        r")\s*([\[\{])",
        re.I,
    )
    for m in lbl_pat.finditer(cleaned):
        prefix = cleaned[max(0, m.start() - 32) : m.start()].lower()
        if re.search(r"\b(?:without|minus|except|excluding|removing|deleting|missing)\s+$", prefix):
            continue
        blk = extract_balanced_block(cleaned, m.start(1))
        if not blk:
            continue
        inner = blk[1:-1]
        epairs = [(int(u), int(v)) for u, v in re.findall(r"[\(\[\{]\s*(\d+)\s*,\s*(\d+)\s*[\)\]\}]", inner)]
        if not epairs:
            epairs = [(int(u), int(v)) for u, v in re.findall(r"\b(\d+)\s*-\s*(\d+)\b", inner)]
        if epairs:
            g = adj_from_edges(epairs)
            if g is not None:
                graphs.append(g)

    # Preserve duplicates so G1 == G2 evaluates as conclusion_holds instead of falling back to notes!
    pairs = []
    for i1 in range(len(graphs)):
        for i2 in range(i1 + 1, len(graphs)):
            g1, g2 = graphs[i1], graphs[i2]
            if g1 == "self_loop" or g2 == "self_loop" or len(g1) == len(g2):
                if (g1, g2) not in pairs:
                    pairs.append((g1, g2))
    return pairs


def check_pair(A, B):
    okA, msgA = is_valid_adj(A)
    if not okA:
        return False, f"hypothesis_fail: first graph invalid ({msgA})"
    okB, msgB = is_valid_adj(B)
    if not okB:
        return False, f"hypothesis_fail: second graph invalid ({msgB})"
    if len(A) != len(B):
        return False, "hypothesis_fail: graphs have different numbers of vertices"
    if not is_connected(A) or not is_connected(B):
        return False, "hypothesis_fail: both graphs must be connected"
    if charpoly_exact(A) != charpoly_exact(B):
        return False, "hypothesis_fail: adjacency characteristic polynomials differ"
    if are_isomorphic(A, B):
        return False, "conclusion_holds: graphs ARE isomorphic"
    return True, f"counterexample_valid: two connected non-isomorphic {len(A)}-vertex graphs share identical adjacency charpoly"


def verify_witness(payload):
    witness = str(payload.get("witness") or "")
    notes = str(payload.get("notes") or "")
    pairs = extract_graph_pairs(witness)
    if not pairs:
        pairs = extract_graph_pairs(witness + "\n" + notes)
    if not pairs:
        return False, "parse_fail: could not extract two graphs G, H"
    first_err = None
    for A, B in pairs:
        ok, detail = check_pair(A, B)
        if ok:
            return True, detail
        if first_err is None or detail.startswith("conclusion_holds:"):
            first_err = detail
    return False, first_err or "parse_fail: no valid graph pair"


def self_test():
    e1 = [[0,1],[0,2],[0,3],[0,4],[0,5],[1,2],[3,4]]
    e2 = [[0,1],[0,2],[0,3],[1,2],[1,3],[2,4],[3,5]]
    A1 = adj_from_edges([tuple(e) for e in e1], 6)
    A2 = adj_from_edges([tuple(e) for e in e2], 6)
    lat1 = r"\\".join("&".join(str(x) for x in r) for r in A1)
    lat2 = r"\\".join("&".join(str(x) for x in r) for r in A2)
    valid_cases = [
        {"witness": json.dumps({"n": 6, "G": e1, "H": e2})},
        {"witness": json.dumps({"m": 6, "Gamma_1": e1, "Gamma_2": e2})},
        {"witness": json.dumps({"M_1": A1, "M_2": A2})},
        {"witness": f"G1 = {e1}, G2 = {e2}"},
        {"witness": r"$E(\Gamma_1) = \{(1,2),(1,3),(1,4),(1,5),(1,6),(2,3),(4,5)\}$, $E(\Gamma_2) = \{(1,2),(1,3),(1,4),(2,3),(2,4),(3,5),(4,6)\}$"},
        {"witness": r"E(G) = \{\{0,1\},\{0,2\},\{0,3\},\{0,4\},\{0,5\},\{1,2\},\{3,4\}\}, E(H) = \{\{0,1\},\{0,2\},\{0,3\},\{1,2\},\{1,3\},\{2,4\},\{3,5\}\}"},
        {"witness": "Gamma_1 = {1-2, 1-3, 1-4, 1-5, 1-6, 2-3, 4-5}; Gamma_2 = {1-2, 1-3, 1-4, 2-3, 2-4, 3-5, 4-6}"},
        {"witness": f"A_G = \\begin{{pmatrix}}{lat1}\\end{{pmatrix}}, A_H = \\begin{{pmatrix}}{lat2}\\end{{pmatrix}}"},
        {"witness": "On V = {0,1,2,3,4,5}, let G have edges {(0,1),(0,2),(0,3),(0,4),(0,5),(1,4),(2,3)} and H have edges {(0,2),(0,3),(0,5),(1,2),(1,3),(1,4),(2,3)}."},
        {"witness": "Finite connected simple graphs on V={0,1,2,3,4,5}: G with edges {(0,1),(0,2),(0,3),(1,2),(1,3),(2,4),(3,5)} and H with edges {(0,1),(0,2),(0,3),(0,4),(0,5),(1,2),(3,4)}."},
    ]
    for i, c in enumerate(valid_cases):
        ok, detail = verify_witness(c)
        assert ok and detail.startswith("counterexample_valid:"), f"valid {i} failed: {detail}"

    disc1 = [[0,1],[0,2],[0,3],[0,4]]
    disc2 = [[0,1],[1,2],[2,3],[3,0]]
    rej_cases = [
        ({"witness": json.dumps({"n": 5, "G": disc1, "H": disc2})}, "hypothesis_fail:"),
        ({"witness": json.dumps({"n": 4, "G": [[0,1],[1,2],[2,3],[3,0]], "H": [[0,2],[2,1],[1,3],[3,0]]})}, "conclusion_holds:"),
        ({"witness": "On V={0,1,2,3}, let G have edges {(0,1),(1,2),(2,3),(3,0)} and H have edges {(0,2),(2,1),(1,3),(3,0)}."}, "conclusion_holds:"),
        ({"witness": "Take G = K_6 without edges {(0,1),(0,2),(0,3),(0,4),(0,5),(1,2),(3,4)} and H = K_6 without edges {(0,1),(0,2),(0,3),(1,2),(1,3),(2,4),(3,5)}."}, "parse_fail:"),
        ({"witness": f"G1 = {e1}, G2 = {e1}", "notes": f"Compare with H = {e2}"}, "conclusion_holds:"),
        ({"witness": json.dumps({"G": [[False, True], [True, False]], "H": [[0, 1], [1, 0]]})}, "hypothesis_fail:"),
        ({"witness": "no graphs here"}, "parse_fail:"),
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
