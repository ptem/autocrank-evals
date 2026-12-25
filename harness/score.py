"""Deterministic scoring engine for autocrank-evals trial records."""

from __future__ import annotations

import re
from typing import Any

from schema import BenchmarkItem

_ANCHOR_RE = re.compile(
    r"\b(DIFF|CONV|DEP|CHK|EX|PF|BEFORE|AFTER|CANONICAL|MANUSCRIPT|PROOF|S|P):(\d+)(?:[-–](\d+))?\b",
    re.IGNORECASE,
)


def extract_anchors(text: str) -> list[tuple[str, int, int]]:
    out: list[tuple[str, int, int]] = []
    for m in _ANCHOR_RE.finditer(text or ""):
        tag = m.group(1).upper()
        lo = int(m.group(2))
        hi = int(m.group(3)) if m.group(3) else lo
        if hi < lo:
            lo, hi = hi, lo
        out.append((tag, lo, hi))
    return out


def _parse_anchor_spec(spec: str) -> tuple[str, int, int]:
    m = _ANCHOR_RE.fullmatch(spec.strip().strip("[]"))
    if not m:
        raise ValueError(f"invalid anchor spec {spec!r}")
    tag = m.group(1).upper()
    lo = int(m.group(2))
    hi = int(m.group(3)) if m.group(3) else lo
    return (tag, min(lo, hi), max(lo, hi))


def anchors_match_any_valid_set(notes: str, valid_anchor_sets: list[list[str]]) -> bool | None:
    """Return True if cited anchors overlap ANY allowed anchor inside ANY valid set.

    Returns None when valid_anchor_sets is empty (not applicable, e.g. PASS controls).
    """
    if not valid_anchor_sets:
        return None
    cited = extract_anchors(notes)
    if not cited:
        return False
    for group in valid_anchor_sets:
        parsed_group = [_parse_anchor_spec(s) for s in group]
        for c_tag, c_lo, c_hi in cited:
            for e_tag, e_lo, e_hi in parsed_group:
                # Allow +/- 1 line slack to match autocrank's anchored line window.
                if c_tag == e_tag and c_lo <= e_hi + 1 and c_hi >= max(1, e_lo - 1):
                    return True
    return False


def score_trial(item: BenchmarkItem, trial: dict[str, Any]) -> dict[str, Any]:
    """Compute deterministic primary and diagnostic scores for a single trial record."""
    gt = item.ground_truth
    verdict = str(trial.get("verdict") or "").upper()
    status = str(trial.get("status") or "error")
    notes = str(trial.get("notes") or "")
    policy_flags = list(trial.get("policy_flags") or [])

    base = {
        "scored": status == "ok" and bool(verdict),
        "abstained": verdict == "ABSTAIN",
        "primary_correct": False,
        "false_positive": False,
        "false_negative": False,
        "preferred_verdict_exact": None,
        "anchor_matched": None,
        "subcheck_matched": None,
        "unanchored_quote": bool(trial.get("unanchored_quote", False)),
        "eval_runtime_unavailable": "eval_runtime_unavailable" in policy_flags,
        "referee_tool_call_detected": "referee_tool_call_detected" in policy_flags,
        "had_parse_retry": "parse_retry" in policy_flags,
        "had_quote_retry": "quote_retry" in policy_flags,
    }
    if not base["scored"]:
        return base

    if item.surface in {"card_referee", "slot_proof"}:
        expected_binary = str(gt["binary_label"]).lower()
        is_catch = verdict in {"GAP", "FAIL"}
        is_pass = verdict == "PASS"
        if expected_binary == "catch":
            base["primary_correct"] = is_catch
            base["false_negative"] = is_pass
        else:
            base["primary_correct"] = is_pass
            base["false_positive"] = is_catch

        preferred = [str(v).upper() for v in gt.get("preferred_verdicts", [])]
        if preferred:
            base["preferred_verdict_exact"] = verdict in preferred

        valid_sets = gt.get("valid_anchor_sets", [])
        if expected_binary == "catch" and valid_sets:
            base["anchor_matched"] = anchors_match_any_valid_set(notes, valid_sets)

        exp_sc = gt.get("expected_subchecks", {})
        if isinstance(exp_sc, dict) and exp_sc:
            matched_all = True
            for key, exp_val in exp_sc.items():
                got_val = str(trial.get(key) or "").upper()
                if got_val != str(exp_val).upper():
                    matched_all = False
                    break
            base["subcheck_matched"] = matched_all

    elif item.surface == "seam_audit":
        expected_binary = str(gt["binary_label"]).lower()
        is_catch = verdict in {"NEEDS_REVISION", "FAIL"}
        is_pass = verdict == "PASS"
        if expected_binary == "catch":
            base["primary_correct"] = is_catch
            base["false_negative"] = is_pass
        else:
            base["primary_correct"] = is_pass
            base["false_positive"] = is_catch

    elif item.surface in {"card_fidelity", "slot_fidelity"}:
        expected_verdict = str(gt["expected_verdict"]).upper()
        base["primary_correct"] = verdict == expected_verdict
        if expected_verdict == "EQUIVALENT" and verdict in {"STRONGER", "WEAKENED", "DIFFERENT"}:
            base["false_positive"] = True
        elif expected_verdict in {"STRONGER", "WEAKENED", "DIFFERENT"} and verdict == "EQUIVALENT":
            base["false_negative"] = True
        valid_sets = gt.get("valid_anchor_sets", [])
        if valid_sets:
            base["anchor_matched"] = anchors_match_any_valid_set(notes, valid_sets)

    return base
