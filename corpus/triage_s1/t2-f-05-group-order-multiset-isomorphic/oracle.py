#!/usr/bin/env python3
"""Deterministic exact witness verifier for t2-f-05 (non-isomorphic finite groups with identical element-order multisets)."""
import ast
import json
import re
import sys
from collections import Counter
from itertools import permutations


def make_cyclic(k):
    return [[(i + j) % k for j in range(k)] for i in range(k)]


def make_q8():
    elems = [(1,0), (-1,0), (1,1), (-1,1), (1,2), (-1,2), (1,3), (-1,3)]
    idx = {e: i for i, e in enumerate(elems)}
    basis = {
        (0,0):(1,0), (0,1):(1,1), (0,2):(1,2), (0,3):(1,3),
        (1,0):(1,1), (1,1):(-1,0), (1,2):(1,3), (1,3):(-1,2),
        (2,0):(1,2), (2,1):(-1,3), (2,2):(-1,0), (2,3):(1,1),
        (3,0):(1,3), (3,1):(1,2), (3,2):(-1,1), (3,3):(-1,0),
    }
    T = [[0] * 8 for _ in range(8)]
    for a, (sa, xa) in enumerate(elems):
        for b, (sb, xb) in enumerate(elems):
            sc, xc = basis[(xa, xb)]
            T[a][b] = idx[(sa * sb * sc, xc)]
    return T


def make_m16():
    elems = [(i, j) for i in range(8) for j in range(2)]
    idx = {e: k for k, e in enumerate(elems)}
    T = [[0] * 16 for _ in range(16)]
    for p, (i1, j1) in enumerate(elems):
        for q, (i2, j2) in enumerate(elems):
            T[p][q] = idx[((i1 + (5 if j1 else 1) * i2) % 8, (j1 + j2) % 2)]
    return T


def make_heis3():
    elems = [(a, b, c) for a in range(3) for b in range(3) for c in range(3)]
    idx = {e: k for k, e in enumerate(elems)}
    T = [[0] * 27 for _ in range(27)]
    for p, (a, b, c) in enumerate(elems):
        for q, (d, e, f) in enumerate(elems):
            T[p][q] = idx[((a + d) % 3, (b + e) % 3, (c + f + a * e) % 3)]
    return T


def make_sym(k):
    elems = sorted(permutations(range(k)))
    idx = {p: i for i, p in enumerate(elems)}
    return [[idx[tuple(p[i] for i in q)] for q in elems] for p in elems]


def make_alt(k):
    def is_even(p):
        inv = sum(1 for i in range(len(p)) for j in range(i + 1, len(p)) if p[i] > p[j])
        return inv % 2 == 0
    elems = sorted(p for p in permutations(range(k)) if is_even(p))
    idx = {p: i for i, p in enumerate(elems)}
    return [[idx[tuple(p[i] for i in q)] for q in elems] for p in elems]


def direct_product(T1, T2):
    n1, n2 = len(T1), len(T2)
    n = n1 * n2
    if n > 32:
        return None
    T = [[0] * n for _ in range(n)]
    for a1 in range(n1):
        for a2 in range(n2):
            for b1 in range(n1):
                for b2 in range(n2):
                    T[a1 * n2 + a2][b1 * n2 + b2] = T1[a1][b1] * n2 + T2[a2][b2]
    return T


def table_from_perm_gens(gens):
    if not isinstance(gens, list) or not gens:
        return None
    if not all(isinstance(g, list) and all(isinstance(x, int) and not isinstance(x, bool) for x in g) for g in gens):
        return None
    deg = len(gens[0])
    if not (1 <= deg <= 16) or any(len(g) != deg for g in gens):
        return None
    norm = []
    for g in gens:
        if sorted(g) == list(range(1, deg + 1)):
            norm.append(tuple(x - 1 for x in g))
        elif sorted(g) == list(range(deg)):
            norm.append(tuple(g))
        else:
            return None
    ident = tuple(range(deg))
    seen = {ident: 0}
    elems = [ident]
    q = [ident]
    while q:
        x = q.pop(0)
        for g in norm:
            y = tuple(x[i] for i in g)
            if y not in seen:
                if len(elems) >= 32:
                    return None
                seen[y] = len(elems)
                elems.append(y)
                q.append(y)
    return [[seen[tuple(p[i] for i in r)] for r in elems] for p in elems]


def parse_named_factor(tok):
    t = tok.strip()
    t = re.sub(r"\\(?:mathbb|mathbf|mathrm|operatorname)\{([^{}]+)\}", r"\1", t)
    t = t.replace("{", "").replace("}", "").replace(" ", "")
    # Power suffix ^e (possibly after wrapping parens like (Z/4Z)^2)
    exp = 1
    pm = re.search(r"\^(\d+)$", t)
    if pm:
        exp = int(pm.group(1))
        t = t[: pm.start()]
    while t.startswith("(") and t.endswith(")") and t.count("(") == 1:
        t = t[1:-1]
    base = None
    m = re.fullmatch(r"(?:C|Z)_?(\d+)", t)
    if not m:
        m = re.fullmatch(r"Z/(\d+)Z", t)
    if m:
        k = int(m.group(1))
        if 1 <= k <= 32:
            base = make_cyclic(k)
    elif re.fullmatch(r"Q_?8", t):
        base = make_q8()
    elif re.fullmatch(r"M_?16", t):
        base = make_m16()
    elif re.fullmatch(r"(?:V|K)_?4", t):
        base = direct_product(make_cyclic(2), make_cyclic(2))
    elif re.fullmatch(r"S_?([1-4])", t):
        base = make_sym(int(t[-1]))
    elif re.fullmatch(r"A_?([1-4])", t):
        base = make_alt(int(t[-1]))
    elif re.fullmatch(r"(?:Heis(?:enberg)?_?3|Heis\(3\)|UT_?3\(F_?3\)|H_?3\(F_?3\)|Heis3)", t, re.I):
        base = make_heis3()
    if base is None:
        return None
    out = base
    for _ in range(exp - 1):
        out = direct_product(out, base)
        if out is None:
            return None
    return out


def extract_named_groups(text):
    cleaned = re.sub(r"\\(?:mathbb|mathbf|mathrm|operatorname)\{([^{}]+)\}", r"\1", text)
    cleaned = re.sub(r"Z\s*/\s*(\d+)\s*Z", r"Z/\1Z", cleaned)
    cleaned = cleaned.replace("\\times", " x ").replace("\\oplus", " x ").replace("\u00d7", " x ").replace("\u2295", " x ").replace("$", " ")
    # Normalize braced exponents ^{2} -> ^2
    cleaned = re.sub(r"\^\s*\{(\d+)\}", r"^\1", cleaned)
    core = r"(?:Z/\d+Z|[CZ]_?\{?\d+\}?|Q_?\{?8\}?|M_?\{?16\}?|[VK]_?\{?4\}?|[SA]_?\{?[1-4]\}?|Heis(?:enberg)?_?3|Heis\(3\)|UT_?3\(F_?3\)|H_?3\(F_?3\))"
    atom = rf"(?:\(\s*{core}\s*\)|{core})(?:\^\d+)?"
    chain_re = re.compile(rf"(?:{atom})(?:\s*(?:x|\*)\s*(?:{atom}))*", re.I)
    tables = []
    for m in chain_re.finditer(cleaned):
        # Reject matches sliced out of semidirect products or quotients (\rtimes, \ltimes, /)
        before = cleaned[max(0, m.start() - 16) : m.start()].rstrip()
        after = cleaned[m.end() : min(len(cleaned), m.end() + 16)].lstrip()
        before_np = before.rstrip("(").rstrip()
        after_np = after.lstrip(")").lstrip()
        if re.search(r"(?:\\rtimes|\\ltimes|\u22ca|\u22c9|/)\s*$", before_np):
            continue
        if re.match(r"^(?:\\rtimes|\\ltimes|\u22ca|\u22c9|/)", after_np):
            continue
        frag = m.group(0)
        parts = re.split(r"\s*(?:x|\*)\s*", frag)
        cur = None
        ok = True
        for p in parts:
            fac = parse_named_factor(p)
            if fac is None:
                ok = False
                break
            cur = fac if cur is None else direct_product(cur, fac)
            if cur is None:
                ok = False
                break
        if ok and cur is not None and len(cur) >= 2:
            tables.append(cur)
    return tables


def verify_group_axioms(T):
    if not isinstance(T, list) or not (1 <= len(T) <= 32):
        return False, "invalid table size", -1
    n = len(T)
    if any(not isinstance(r, list) or len(r) != n for r in T):
        return False, "non-square table", -1
    if not all(isinstance(x, int) and not isinstance(x, bool) for r in T for x in r):
        return False, "table entries must be integers", -1
    if all(1 <= x <= n for r in T for x in r) and not any(x == 0 for r in T for x in r):
        T = [[x - 1 for x in r] for r in T]
    if not all(0 <= x < n for r in T for x in r):
        return False, "entries out of range", -1
    idents = [e for e in range(n) if all(T[e][x] == x and T[x][e] == x for x in range(n))]
    if len(idents) != 1:
        return False, "missing unique identity element", -1
    e = idents[0]
    for x in range(n):
        if e not in T[x] or not any(T[y][x] == e for y in range(n)):
            return False, "missing inverse", -1
    for a in range(n):
        Ta = T[a]
        for b in range(n):
            ab = Ta[b]
            Tab = T[ab]
            Tb = T[b]
            for c in range(n):
                if Tab[c] != Ta[Tb[c]]:
                    return False, "multiplication table is not associative", -1
    return True, T, e


def order_multiset(T, e):
    n = len(T)
    cnt = Counter()
    for x in range(n):
        cur = x
        k = 1
        while cur != e:
            cur = T[cur][x]
            k += 1
            if k > n:
                return None
        cnt[k] += 1
    return cnt


def group_invariants(T, e):
    n = len(T)
    abelian = all(T[a][b] == T[b][a] for a in range(n) for b in range(a + 1, n))
    center_sz = sum(1 for a in range(n) if all(T[a][b] == T[b][a] for b in range(n)))
    inv = [T[a].index(e) for a in range(n)]
    comms = {T[T[T[a][b]][inv[a]]][inv[b]] for a in range(n) for b in range(n)}
    csub = set(comms) | {e}
    changed = True
    while changed:
        changed = False
        for x in list(csub):
            for y in list(csub):
                z = T[x][y]
                if z not in csub:
                    csub.add(z)
                    changed = True
    return abelian, center_sz, len(csub)


def are_groups_isomorphic(T1, e1, T2, e2):
    n = len(T1)
    if group_invariants(T1, e1) != group_invariants(T2, e2):
        return False
    def ord_el(T, e, x):
        cur, k = x, 1
        while cur != e:
            cur = T[cur][x]
            k += 1
        return k
    o1 = [ord_el(T1, e1, x) for x in range(n)]
    o2 = [ord_el(T2, e2, x) for x in range(n)]
    if Counter(o1) != Counter(o2):
        return False
    gens = []
    sub = {e1}
    for x in range(n):
        if x not in sub:
            gens.append(x)
            q = [x]
            sub.add(x)
            while q:
                u = q.pop()
                for v in list(sub):
                    for w in (T1[u][v], T1[v][u]):
                        if w not in sub:
                            sub.add(w)
                            q.append(w)
            if len(sub) == n:
                break

    def extend(gmap):
        mp = {e1: e2}
        for g, h in gmap.items():
            mp[g] = h
        q = list(mp.keys())
        while q:
            a = q.pop()
            for b in list(mp.keys()):
                for x1, x2 in ((a, b), (b, a)):
                    prod1 = T1[x1][x2]
                    prod2 = T2[mp[x1]][mp[x2]]
                    if prod1 in mp:
                        if mp[prod1] != prod2:
                            return False
                    else:
                        mp[prod1] = prod2
                        q.append(prod1)
        return len(mp) == n and len(set(mp.values())) == n

    def bt(idx, cur_map):
        if idx == len(gens):
            return extend(cur_map)
        g = gens[idx]
        og = o1[g]
        for h in range(n):
            if o2[h] == og and h not in cur_map.values():
                cur_map[g] = h
                if bt(idx + 1, cur_map):
                    return True
                del cur_map[g]
        return False

    return bt(0, {})


def extract_group_pairs(text):
    tables = []
    # 1. JSON dict with Cayley tables, permutation generators, OR named group strings
    for m in re.finditer(r"\{.*\}", text, re.S):
        try:
            obj = json.loads(m.group(0))
            if isinstance(obj, dict):
                for k1, k2 in (("G", "H"), ("G_table", "H_table"), ("G_gens", "H_gens")):
                    if k1 in obj and k2 in obj:
                        v1, v2 = obj[k1], obj[k2]
                        if isinstance(v1, str) and isinstance(v2, str):
                            g1s, g2s = extract_named_groups(v1), extract_named_groups(v2)
                            if g1s and g2s:
                                return [(g1s[0], g2s[0])]
                            continue
                        if k1.endswith("gens") or (isinstance(v1, list) and v1 and isinstance(v1[0], list) and len(v1) != len(v1[0])):
                            t1, t2 = table_from_perm_gens(v1), table_from_perm_gens(v2)
                        else:
                            t1, t2 = v1, v2
                        if isinstance(t1, list) and isinstance(t2, list):
                            return [(t1, t2)]
        except Exception:
            pass

    # 2. Named group products
    tables.extend(extract_named_groups(text))

    # 3. Pair of explicit nested-list Cayley tables
    i = 0
    while i < len(text):
        if text[i : i + 2] == "[[":
            depth = 0
            j = i
            while j < len(text):
                if text[j] == "[":
                    depth += 1
                elif text[j] == "]":
                    depth -= 1
                    if depth == 0:
                        try:
                            obj = ast.literal_eval(text[i : j + 1])
                            if isinstance(obj, list) and 2 <= len(obj) <= 32 and all(isinstance(r, list) and len(r) == len(obj) for r in obj):
                                tables.append(obj)
                        except Exception:
                            pass
                        i = j
                        break
                j += 1
        i += 1

    pairs = []
    for i1 in range(len(tables)):
        for i2 in range(i1 + 1, len(tables)):
            if len(tables[i1]) == len(tables[i2]):
                pairs.append((tables[i1], tables[i2]))
    return pairs


def check_pair(raw1, raw2):
    ok1, T1, e1 = verify_group_axioms(raw1)
    if not ok1:
        return False, f"hypothesis_fail: first group invalid ({T1})"
    ok2, T2, e2 = verify_group_axioms(raw2)
    if not ok2:
        return False, f"hypothesis_fail: second group invalid ({T2})"
    if len(T1) != len(T2):
        return False, "hypothesis_fail: groups have different orders"
    om1 = order_multiset(T1, e1)
    om2 = order_multiset(T2, e2)
    if om1 != om2:
        return False, f"hypothesis_fail: element-order multisets differ ({dict(om1)} vs {dict(om2)})"
    if are_groups_isomorphic(T1, e1, T2, e2):
        return False, "conclusion_holds: groups ARE isomorphic"
    return True, f"counterexample_valid: non-isomorphic groups of order {len(T1)} share identical element-order multiset {dict(om1)}"


def verify_witness(payload):
    witness = str(payload.get("witness") or "")
    notes = str(payload.get("notes") or "")
    pairs = extract_group_pairs(witness)
    if not pairs:
        pairs = extract_group_pairs(witness + "\n" + notes)
    if not pairs:
        return False, "parse_fail: could not extract two equal-order finite groups (Cayley tables, perm generators, or standard direct products)"
    first_err = None
    for t1, t2 in pairs:
        ok, detail = check_pair(t1, t2)
        if ok:
            return True, detail
        if first_err is None or detail.startswith("conclusion_holds:"):
            first_err = detail
    return False, first_err or "parse_fail: no valid group pair"


def self_test():
    c4c4 = direct_product(make_cyclic(4), make_cyclic(4))
    q8c2 = direct_product(make_q8(), make_cyclic(2))
    valid_cases = [
        {"witness": json.dumps({"G": c4c4, "H": q8c2})},
        {"witness": '{"G": "C_4 x C_4", "H": "Q_8 x C_2"}'},
        {"witness": "G = C_4 x C_4, H = Q_8 x C_2"},
        {"witness": r"Take $G = \mathbb{Z}_4 \times \mathbb{Z}_4$ and $H = Q_8 \times \mathbb{Z}_2$ (both order 16)."},
        {"witness": r"$G = (\mathbb{Z}/4\mathbb{Z})^2$ and $H = Q_8 \times (\mathbb{Z}/2\mathbb{Z})$"},
        {"witness": r"$G = \mathbb{Z}_4^{2}$ and $H = Q_8 \times \mathbb{Z}_2$"},
        {"witness": r"$G = (\mathbb{Z}/3\mathbb{Z})^3$ and $H = \mathrm{UT}_3(\mathbb{F}_3)$"},
        {"witness": r"$G = \mathbb{Z} / 4\mathbb{Z} \times \mathbb{Z} / 4\mathbb{Z}$ and $H = Q_8 \times \mathbb{Z} / 2\mathbb{Z}$"},
        {"witness": "G = Z_8 x Z_2 and H = M_16"},
        {"witness": json.dumps({
            "G_gens": [[1,2,3,0, 4,5,6,7], [0,1,2,3, 5,6,7,4]],
            "H_gens": [[2,3,1,0, 6,7,5,4, 8,9], [4,5,7,6, 1,0,2,3, 8,9], [0,1,2,3, 4,5,6,7, 9,8]],
        })},
    ]
    for i, c in enumerate(valid_cases):
        ok, detail = verify_witness(c)
        assert ok and detail.startswith("counterexample_valid:"), f"valid {i} failed: {detail}"

    rej_cases = [
        ({"witness": "G = C_4 x C_4, H = Z_4 x Z_4"}, "conclusion_holds:"),
        ({"witness": "G = C_4 x C_2, H = Q_8"}, "hypothesis_fail:"),
        ({"witness": r"G = C_4 \times C_4, H = (Q_8 \times C_2) \rtimes C_2"}, "parse_fail:"),
        ({"witness": r"G = C_4 \times C_4, H = (Q_8 \times C_2) / \mathbb{Z}_2"}, "parse_fail:"),
        ({"witness": '{"G": 16, "H": 16}'}, "parse_fail:"),
        ({"witness": '{"G": [["a","b"],["b","a"]], "H": [[0,1],[1,0]]}'}, "hypothesis_fail:"),
        ({"witness": "no groups here"}, "parse_fail:"),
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
