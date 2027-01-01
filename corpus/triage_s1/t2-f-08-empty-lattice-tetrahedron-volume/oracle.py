#!/usr/bin/env python3
"""Deterministic exact-integer witness verifier for t2-f-08 (empty lattice tetrahedron with volume != 1/6)."""
import json
import re
import sys


def det3(u, v, w):
    return (
        u[0] * (v[1] * w[2] - v[2] * w[1])
        - u[1] * (v[0] * w[2] - v[2] * w[0])
        + u[2] * (v[0] * w[1] - v[1] * w[0])
    )


def sub(a, b):
    return (a[0] - b[0], a[1] - b[1], a[2] - b[2])


def extract_tetrahedra(text):
    cleaned = text.replace("\u2212", "-").replace("\u2013", "-")
    tets = []
    # 1. JSON dict or list of 4 triples
    for m in re.finditer(r"(\{.*\}|\[.*\])", cleaned, re.S):
        try:
            obj = json.loads(m.group(0))
            pts = obj.get("vertices") if isinstance(obj, dict) else obj
            if isinstance(obj, dict) and all(k in obj for k in ("v0", "v1", "v2", "v3")):
                pts = [obj["v0"], obj["v1"], obj["v2"], obj["v3"]]
            if isinstance(pts, list) and len(pts) == 4 and all(
                isinstance(p, list) and len(p) == 3 and all(isinstance(c, int) and not isinstance(c, bool) for c in p)
                for p in pts
            ):
                tets.append([tuple(p) for p in pts])
        except Exception:
            pass
    if tets:
        return tets

    # 2. LaTeX 3D column vectors \begin{pmatrix} x \\ y \\ z \end{pmatrix}
    col_pts = []
    for m in re.finditer(r"\\begin\{(?:[pbvV]|small)?matrix\}(.*?)\\end\{(?:[pbvV]|small)?matrix\}", cleaned, re.S):
        parts = [p.strip() for p in re.split(r"\\\\", m.group(1).strip()) if p.strip()]
        if len(parts) == 3 and all(re.fullmatch(r"[+-]?\d+", p) for p in parts):
            col_pts.append((int(parts[0]), int(parts[1]), int(parts[2])))
    if len(col_pts) >= 4:
        tets.append(col_pts[:4])

    # 3. Explicit 3-tuples (x, y, z) or [x, y, z] — take first 4 directly (NEVER deduplicate to pull a 5th prose tuple!)
    hits = re.findall(r"[\(\[]\s*([+-]?\d+)\s*,\s*([+-]?\d+)\s*,\s*([+-]?\d+)\s*[\)\]]", cleaned)
    if len(hits) >= 4:
        pts = [(int(x), int(y), int(z)) for x, y, z in hits]
        tets.append(pts[:4])

    return tets


def check_tet(verts):
    if len(set(verts)) != 4:
        return False, "hypothesis_fail: vertices must be 4 distinct integer points"
    v0, v1, v2, v3 = verts
    e1, e2, e3 = sub(v1, v0), sub(v2, v0), sub(v3, v0)
    signed_det = det3(e1, e2, e3)
    D = abs(signed_det)
    if D == 0:
        return False, "hypothesis_fail: four vertices are coplanar (volume 0)"
    xs = [p[0] for p in verts]
    ys = [p[1] for p in verts]
    zs = [p[2] for p in verts]
    box_size = (max(xs) - min(xs) + 1) * (max(ys) - min(ys) + 1) * (max(zs) - min(zs) + 1)
    if box_size > 100_000:
        return False, f"hypothesis_fail: bounding box too large ({box_size} > 100000)"

    vset = set(verts)
    sgn = 1 if signed_det > 0 else -1
    for x in range(min(xs), max(xs) + 1):
        for y in range(min(ys), max(ys) + 1):
            for z in range(min(zs), max(zs) + 1):
                p = (x, y, z)
                if p in vset:
                    continue
                d = sub(p, v0)
                n1 = sgn * det3(d, e2, e3)
                if n1 < 0 or n1 > D:
                    continue
                n2 = sgn * det3(e1, d, e3)
                if n2 < 0 or n1 + n2 > D:
                    continue
                n3 = sgn * det3(e1, e2, d)
                if n3 < 0 or n1 + n2 + n3 > D:
                    continue
                return False, f"hypothesis_fail: tetrahedron contains extra lattice point {p}"

    if D == 1:
        return False, "conclusion_holds: empty lattice tetrahedron has volume 1/6"
    return True, f"counterexample_valid: empty lattice tetrahedron has |det|={D} (volume {D}/6 != 1/6)"


def verify_witness(payload):
    witness = str(payload.get("witness") or "")
    notes = str(payload.get("notes") or "")
    tets = extract_tetrahedra(witness)
    if not tets:
        tets = extract_tetrahedra(witness + "\n" + notes)
    if not tets:
        return False, "parse_fail: could not extract 4 integer 3D vertices"
    first_err = None
    for verts in tets:
        ok, detail = check_tet(verts)
        if ok:
            return True, detail
        if first_err is None or detail.startswith("conclusion_holds:"):
            first_err = detail
    return False, first_err or "parse_fail: no valid tetrahedron"


def self_test():
    valid_cases = [
        {"witness": '{"vertices": [[0,0,0], [1,0,0], [0,1,0], [1,1,2]]}'},
        {"witness": "v0 = (0,0,0), v1 = (1,0,0), v2 = (0,1,0), v3 = (1,1,2)"},
        {"witness": "Vertices (0, 0, 0), (\u22121, 0, 0), (0, \u22121, 0), (\u22121, \u22121, 2)"},
        {"witness": r"$\begin{pmatrix}0\\0\\0\end{pmatrix}, \begin{pmatrix}1\\0\\0\end{pmatrix}, \begin{pmatrix}0\\1\\0\end{pmatrix}, \begin{pmatrix}1\\1\\3\end{pmatrix}$"},
        {"witness": "[(0,0,0), (1,0,0), (0,1,0), (1,1,5)]"},
    ]
    for i, c in enumerate(valid_cases):
        ok, detail = verify_witness(c)
        assert ok and detail.startswith("counterexample_valid:"), f"valid {i} failed: {detail}"

    rej_cases = [
        ({"witness": "(0,0,0), (1,0,0), (0,1,0), (0,0,1)"}, "conclusion_holds:"),
        ({"witness": "(0,0,0), (2,0,0), (0,1,0), (0,0,1)"}, "hypothesis_fail:"),
        ({"witness": "(0,0,0), (1,0,0), (0,1,0), (1,1,0)"}, "hypothesis_fail:"),
        ({"witness": "v0=(0,0,0), v1=(1,0,0), v2=(0,1,0), v3=(1,0,0) (typo, unlike (1,1,2))"}, "hypothesis_fail:"),
        ({"witness": "no vertices here"}, "parse_fail:"),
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
