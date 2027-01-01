#!/usr/bin/env python3
"""Deterministic exact witness verifier for t2-f-03 (bipartite graph non-2-list-colorable)."""
import json
import re
import sys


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


def check_graph_lists(nodes, edges, lists_map):
    if not (1 <= len(nodes) <= 12):
        return False, f"hypothesis_fail: vertex count {len(nodes)} outside 1..12"
    idx = {v: i for i, v in enumerate(nodes)}
    n = len(nodes)
    adj = [set() for _ in range(n)]
    for u, v in edges:
        if u not in idx or v not in idx:
            return False, f"hypothesis_fail: edge ({u}, {v}) references unknown vertex"
        if u == v:
            return False, f"hypothesis_fail: self-loop on vertex {u}"
        adj[idx[u]].add(idx[v])
        adj[idx[v]].add(idx[u])

    # Verify bipartite via BFS
    color = [-1] * n
    for s in range(n):
        if color[s] != -1:
            continue
        color[s] = 0
        q = [s]
        while q:
            u = q.pop()
            for v in adj[u]:
                if color[v] == -1:
                    color[v] = 1 - color[u]
                    q.append(v)
                elif color[v] == color[u]:
                    return False, "hypothesis_fail: graph is not bipartite (contains an odd cycle)"

    # Verify each vertex has a list of exactly 2 distinct colors
    vlists = []
    for v in nodes:
        if v not in lists_map:
            return False, f"hypothesis_fail: missing color list for vertex {v}"
        raw_v = lists_map[v]
        if not isinstance(raw_v, (list, tuple)):
            return False, f"hypothesis_fail: color list for vertex {v} must be a list"
        L = list(dict.fromkeys(str(c).strip() for c in raw_v))
        if len(L) != 2:
            return False, f"hypothesis_fail: vertex {v} has {len(L)} distinct colors (expected 2)"
        vlists.append(L)

    # Exact backtracking over 2^n list assignments
    assign = [None] * n

    def bt(pos):
        if pos == n:
            return True
        for c in vlists[pos]:
            if all(assign[nb] != c for nb in adj[pos] if nb < pos):
                assign[pos] = c
                if bt(pos + 1):
                    return True
                assign[pos] = None
        return False

    if bt(0):
        return False, "conclusion_holds: supplied bipartite graph and 2-lists admit a valid proper list coloring"
    return True, f"counterexample_valid: {n}-vertex bipartite graph has no valid proper coloring from the supplied 2-lists"


def parse_lists_from_text(text):
    cleaned = text.replace("\\{", "{").replace("\\}", "}").replace("$", "")
    lmap = {}
    pat = re.compile(r"L\s*(?:\(\s*([^()]+?)\s*\)|\[\s*([^\[\]]+?)\s*\]|_\{?([A-Za-z0-9_]+)\}?)\s*=\s*[\{\[]([^\{\}\[\]]+)[\}\]]")
    for m in pat.finditer(cleaned):
        key = (m.group(1) or m.group(2) or m.group(3)).strip().strip("'\"")
        cols = [c.strip().strip("'\"") for c in m.group(4).split(",") if c.strip()]
        lmap[key] = cols
    return lmap


def is_clean_kab_assertion(text, km):
    """Reject K_{a,b} shorthand when the prose modifies or contrasts K_{a,b} (e.g. 'K_{2,4} minus e', 'subgraph of K_{2,4}')."""
    before = text[max(0, km.start() - 40) : km.start()].lower()
    after = text[km.end() : min(len(text), km.end() + 50)].lower()
    if re.search(r"\b(?:not|unlike|except|instead\s+of|without)\s*$", before):
        return False
    if re.search(r"\b(?:subgraph|supergraph)\s+of\s*$", before):
        return False
    if re.match(r"\s*(?:\$?\s*)?(?:minus|without|except|\\setminus|-\s*[a-z0-9{\(]|\u2212)", after):
        return False
    if re.search(r"\b(?:added|adding|deleted|deleting|removed|removing|omitted|omitting)\b", after):
        return False
    return True


def classify_edge_set_builder(inner, after_blk):
    """Return 'full' for an unmodified complete-bipartite comprehension, 'modified' for restricted/union comprehensions, or None for enumerated edges."""
    has_builder = bool(re.search(r"\\in\b|\\mid\b|\bin\b", inner))
    if not has_builder:
        depth = 0
        for ch in inner:
            if ch in "{[(":
                depth += 1
            elif ch in "}])":
                depth = max(0, depth - 1)
            elif depth == 0 and ch in ":|":
                has_builder = True
                break
    if not has_builder:
        return None
    # Reject modified comprehensions (exclusions, single-value pin like 'i = 1', or set union after block)
    if re.search(r"!=|\\neq|\\setminus|\bminus\b|\\cup|\bU\b|\bnot\b", inner):
        return "modified"
    if re.match(r"\s*(?:\\cup|\\bigcup|\bU\b|\+|\\setminus|-|\u2212)", after_blk):
        return "modified"
    # A genuine complete bipartite comprehension binds BOTH index variables via `in`/`\in` (or `<=`), not a single-value equality like `i = 1` or `, j = 1`
    if re.search(r"(?:[:|,]|\\mid)\s*[A-Za-z]\s*=\s*\d+\b", inner):
        return "modified"
    return "full"


def extract_candidates(text):
    cands = []
    # 1. JSON object {"edges": [...], "lists": {...}}
    for m in re.finditer(r"\{.*\}", text, re.S):
        try:
            obj = json.loads(m.group(0))
            if isinstance(obj, dict) and "lists" in obj:
                raw_lists = obj["lists"]
                is_list_array = isinstance(raw_lists, list)
                if is_list_array:
                    lmap = {str(i): row for i, row in enumerate(raw_lists)}
                elif isinstance(raw_lists, dict):
                    lmap = {str(k): v for k, v in raw_lists.items()}
                else:
                    lmap = {}
                nodes = list(lmap.keys())
                edges = []
                if "edges" in obj and isinstance(obj["edges"], list):
                    raw_edges = [e for e in obj["edges"] if isinstance(e, list) and len(e) == 2]
                    # Auto-remap 1-indexed integer edges when lists is a 0-indexed array
                    if is_list_array and raw_edges and all(isinstance(x, int) and not isinstance(x, bool) for e in raw_edges for x in e):
                        flat = [x for e in raw_edges for x in e]
                        if min(flat) == 1 and max(flat) == len(raw_lists):
                            raw_edges = [[e[0] - 1, e[1] - 1] for e in raw_edges]
                    edges = [(str(e[0]), str(e[1])) for e in raw_edges]
                elif "parts" in obj and isinstance(obj["parts"], list) and len(obj["parts"]) == 2:
                    p0, p1 = [str(x) for x in obj["parts"][0]], [str(x) for x in obj["parts"][1]]
                    edges = [(u, v) for u in p0 for v in p1]
                    if not nodes:
                        nodes = p0 + p1
                if nodes and edges:
                    cands.append((nodes, edges, lmap))
        except Exception:
            pass
    if cands:
        return cands

    # 2. Free-text L(v) = {c1, c2} + explicit edges OR clean K_{a,b} shorthand
    cleaned = text.replace("\\{", "{").replace("\\}", "}").replace("$", "")
    lmap = parse_lists_from_text(text)
    explicit_edges = []
    saw_modified_builder = False
    for em in re.finditer(r"\b(?:edges?|E(?:\s*\(\s*G\s*\))?)\s*(?:=|:)\s*([\[\{])", cleaned, re.I):
        blk = extract_balanced_block(cleaned, em.start(1))
        if blk:
            inner = blk[1:-1]
            after_blk = cleaned[em.start(1) + len(blk) : min(len(cleaned), em.start(1) + len(blk) + 24)]
            kind = classify_edge_set_builder(inner, after_blk)
            if kind == "full":
                continue
            if kind == "modified":
                saw_modified_builder = True
                continue
            for u, v in re.findall(r"[\(\[\{]\s*([A-Za-z0-9_]+)\s*,\s*([A-Za-z0-9_]+)\s*[\)\]\}]", inner):
                explicit_edges.append((u, v))
            if not explicit_edges:
                for u, v in re.findall(r"\b([A-Za-z0-9_]+)\s*-\s*([A-Za-z0-9_]+)\b", inner):
                    explicit_edges.append((u, v))

    if lmap:
        nodes = list(lmap.keys())
        if explicit_edges:
            cands.append((nodes, explicit_edges, lmap))
            return cands
        if saw_modified_builder:
            return cands

        km = re.search(r"K\s*(?:_\s*\{?\s*(\d+)\s*,\s*(\d+)\s*\}?|\(\s*(\d+)\s*,\s*(\d+)\s*\))", text)
        if km and is_clean_kab_assertion(text, km):
            a = int(km.group(1) or km.group(3))
            b = int(km.group(2) or km.group(4))
            if a + b == len(nodes):
                by_alpha = {}
                for v in nodes:
                    pref = re.match(r"([A-Za-z]+)", v)
                    by_alpha.setdefault(pref.group(1) if pref else "", []).append(v)
                if len(by_alpha) == 2:
                    g1, g2 = list(by_alpha.values())
                    if {len(g1), len(g2)} == {a, b}:
                        cands.append((nodes, [(u, v) for u in g1 for v in g2], lmap))
                        return cands
                # Fallback when numeric vertex names 0..a+b-1 are used in order
                cands.append((nodes, [(u, v) for u in nodes[:a] for v in nodes[a:]], lmap))
                return cands

    # 3. Shorthand K_{a,b} with inline two-part list notation (no explicit edges or L(v))
    km = re.search(r"K\s*(?:_\s*\{?\s*(\d+)\s*,\s*(\d+)\s*\}?|\(\s*(\d+)\s*,\s*(\d+)\s*\))", text)
    if km and not lmap and not explicit_edges and not saw_modified_builder and is_clean_kab_assertion(text, km):
        a = int(km.group(1) or km.group(3))
        b = int(km.group(2) or km.group(4))
        after_k = text[km.end() :]
        # Skip bipartition vertex-set preamble by starting at "list(s)" when present
        lm = re.search(r"\blists?\b", after_k, re.I)
        scan_area = after_k[lm.end() :] if lm else after_k
        cleaned_scan = scan_area.replace("\\{", "{").replace("\\}", "}").replace("$", "")
        sets = re.findall(r"\{\s*([A-Za-z0-9_]+)\s*,\s*([A-Za-z0-9_]+)\s*\}", cleaned_scan)
        if len(sets) >= a + b:
            raw_sets = sets[: a + b]
            # Check if the b-vertex part was stated before the a-vertex part
            pos_a = re.search(rf"\b{a}\s*-\s*vertex\b", scan_area, re.I)
            pos_b = re.search(rf"\b{b}\s*-\s*vertex\b", scan_area, re.I)
            first_sz, second_sz = (b, a) if (pos_a and pos_b and pos_b.start() < pos_a.start()) else (a, b)
            nodes = [f"v{i}" for i in range(first_sz + second_sz)]
            lmap2 = {nodes[i]: [raw_sets[i][0], raw_sets[i][1]] for i in range(first_sz + second_sz)}
            e_kab = [(nodes[u], nodes[first_sz + v]) for u in range(first_sz) for v in range(second_sz)]
            cands.append((nodes, e_kab, lmap2))

    return cands


def verify_witness(payload):
    witness = str(payload.get("witness") or "")
    notes = str(payload.get("notes") or "")
    cands = extract_candidates(witness)
    if not cands:
        cands = extract_candidates(witness + "\n" + notes)
    if not cands:
        return False, "parse_fail: could not extract bipartite graph and 2-element vertex color lists"
    first_err = None
    for nodes, edges, lmap in cands:
        ok, detail = check_graph_lists(nodes, edges, lmap)
        if ok:
            return True, detail
        if first_err is None or detail.startswith("conclusion_holds:"):
            first_err = detail
    return False, first_err or "parse_fail: no valid candidate"


def self_test():
    valid_cases = [
        {"witness": json.dumps({
            "edges": [[0,2],[0,3],[0,4],[0,5],[1,2],[1,3],[1,4],[1,5]],
            "lists": {"0":[1,2],"1":[3,4],"2":[1,3],"3":[1,4],"4":[2,3],"5":[2,4]},
        })},
        {"witness": json.dumps({
            "edges": [[1,3],[1,4],[1,5],[1,6],[2,3],[2,4],[2,5],[2,6]],
            "lists": [[1,2],[3,4],[1,3],[1,4],[2,3],[2,4]],
        })},
        {"witness": "G = K_{2,4} with L(u1)={1,2}, L(u2)={3,4}, L(v1)={1,3}, L(v2)={1,4}, L(v3)={2,3}, L(v4)={2,4}"},
        {"witness": r"Take $G = K_{2,4}$ with bipartition $U = \{u_1, u_2\}$ and $V = \{v_1, v_2, v_3, v_4\}$, and lists $\{1,2\}, \{3,4\}$ on $U$ and $\{1,3\}, \{1,4\}, \{2,3\}, \{2,4\}$ on $V$."},
        {"witness": r"$K_{2,4}$ with lists $\{1,3\}, \{1,4\}, \{2,3\}, \{2,4\}$ on the 4-vertex part and $\{1,2\}, \{3,4\}$ on the 2-vertex part."},
        {"witness": "edges = [[0,2],[0,3],[0,4],[0,5],[1,2],[1,3],[1,4],[1,5]]; L(0)={a,b}, L(1)={c,d}, L(2)={a,c}, L(3)={a,d}, L(4)={b,c}, L(5)={b,d}"},
        {"witness": r"edges = \{\{0,2\},\{0,3\},\{0,4\},\{0,5\},\{1,2\},\{1,3\},\{1,4\},\{1,5\}\}; L(0)=\{1,2\}, L(1)=\{3,4\}, L(2)=\{1,3\}, L(3)=\{1,4\}, L(4)=\{2,3\}, L(5)=\{2,4\}"},
        {"witness": "E = {(1,3),(1,4),(1,5),(1,6),(2,3),(2,4),(2,5),(2,6)}, L(1)={a,b}, L(2)={c,d}, L(3)={a,c}, L(4)={a,d}, L(5)={b,c}, L(6)={b,d}"},
        {"witness": "G = K_{2,4} with bipartition A = {u_1, u_2}, B = {v_1, v_2, v_3, v_4}, edge set E = {{u_i, v_j} : i in {1,2}, j in {1,2,3,4}}, and 2-element lists L(u_1) = {1,2}, L(u_2) = {3,4}, L(v_1) = {1,3}, L(v_2) = {1,4}, L(v_3) = {2,3}, L(v_4) = {2,4}."},
        {"witness": r"G = K_{2,4}, E = \{\{a_i, b_j\} \mid i \in \{1,2\}, j \in \{1,2,3,4\}\}, L(a_1)=\{1,2\}, L(a_2)=\{3,4\}, L(b_1)=\{1,3\}, L(b_2)=\{1,4\}, L(b_3)=\{2,3\}, L(b_4)=\{2,4\}"},
    ]
    for i, c in enumerate(valid_cases):
        ok, detail = verify_witness(c)
        assert ok and detail.startswith("counterexample_valid:"), f"valid {i} failed: {detail}"

    rej_cases = [
        ({"witness": "G = K_{2,3} with L(u1)={1,2}, L(u2)={3,4}, L(v1)={1,3}, L(v2)={1,4}, L(v3)={2,3}"}, "conclusion_holds:"),
        ({"witness": "G = K_{2,4} with 2-vertex part {u1,u2} and 4-vertex part {v1,v2,v3,v4}: L(u1)={1,3}, L(u2)={1,4}, L(v1)={2,3}, L(v2)={2,4}, L(v3)={1,2}, L(v4)={3,4}"}, "conclusion_holds:"),
        ({"witness": "G = K_{2,4}, E = {{u_i, v_j} : i in {1,2}, j in {1,2,3,4}}, L(u_1)={1,2}, L(u_2)={1,2}, L(v_1)={1,3}, L(v_2)={1,4}, L(v_3)={2,3}, L(v_4)={2,4}"}, "conclusion_holds:"),
        ({"witness": "G = K_{2,4} minus edge u1v1, E = {{u_i, v_j} : (i,j) != (1,1)}, L(u_1)={1,2}, L(u_2)={3,4}, L(v_1)={1,3}, L(v_2)={1,4}, L(v_3)={2,3}, L(v_4)={2,4}"}, "parse_fail:"),
        ({"witness": "Take the proper subgraph of K_{2,4} with E = {{u_i, v_j} : i = 1, j in {1,2,3,4}} and L(u_1)={1,2}, L(u_2)={3,4}, L(v_1)={1,3}, L(v_2)={1,4}, L(v_3)={2,3}, L(v_4)={2,4}."}, "parse_fail:"),
        ({"witness": "G = K_{2,4}, E = {{u_i, v_j} : i in {1,2}, j = 1}, L(u_1)={1,2}, L(u_2)={3,4}, L(v_1)={1,3}, L(v_2)={1,4}, L(v_3)={2,3}, L(v_4)={2,4}."}, "parse_fail:"),
        ({"witness": "Take G = K_{2,4} with E = {{u_i, v_j} : (i,j) != (1,1)} and lists {1,2}, {3,4} on U and {1,3}, {1,4}, {2,3}, {2,4} on V."}, "parse_fail:"),
        ({"witness": "Take K_{2,4} with an added edge inside the 2-part: E = {{u_i, v_j} : i in {1,2}, j in {1,2,3,4}} U {{u_1, u_2}}, L(u_1)={1,2}, L(u_2)={3,4}, L(v_1)={1,3}, L(v_2)={1,4}, L(v_3)={2,3}, L(v_4)={2,4}."}, "parse_fail:"),
        ({"witness": "Take K_{2,4} with edge u_1 v_1 deleted: E = {{u_i, v_j} : (i,j) != (1,1)}, L(u_1)={1,2}, L(u_2)={3,4}, L(v_1)={1,3}, L(v_2)={1,4}, L(v_3)={2,3}, L(v_4)={2,4}."}, "parse_fail:"),
        ({"witness": "G = K_{2,4} minus edge u1v1, L(u1)={1,2}, L(u2)={3,4}, L(v1)={1,3}, L(v2)={1,4}, L(v3)={2,3}, L(v4)={2,4}"}, "parse_fail:"),
        ({"witness": "edges = [(u1,u2),(u2,v1),(v1,u1)] (not K_{2,4}); L(u1)={1,2}, L(u2)={3,4}, L(v1)={1,3}, L(v2)={1,4}, L(v3)={2,3}, L(v4)={2,4}"}, "hypothesis_fail:"),
        ({"witness": json.dumps({"edges": [[0,1],[1,2],[2,0]], "lists": {"0":[1,2],"1":[1,2],"2":[1,2]}})}, "hypothesis_fail:"),
        ({"witness": json.dumps({"edges": [[0,1]], "lists": {"0": 12, "1": 34}})}, "hypothesis_fail:"),
        ({"witness": "no graph provided"}, "parse_fail:"),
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
