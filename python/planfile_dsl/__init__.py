"""Ultra-fast natural language DSL parser and filter evaluator with Rust acceleration."""

from __future__ import annotations

from typing import Any

try:
    from .planfile_dsl_rs import (
        parse_dsl as _rs_parse_dsl,
        evaluate_filter as _rs_evaluate_filter,
        DSLCommand as _RsDSLCommand,
    )
    HAS_RUST_DSL = True
except ImportError:
    try:
        from planfile_dsl_rs import (
            parse_dsl as _rs_parse_dsl,
            evaluate_filter as _rs_evaluate_filter,
            DSLCommand as _RsDSLCommand,
        )
        HAS_RUST_DSL = True
    except ImportError:
        HAS_RUST_DSL = False
        _rs_parse_dsl = None
        _rs_evaluate_filter = None
        _RsDSLCommand = None


class DSLParser:
    """Natural language DSL parser for planfile commands."""

    def parse(self, text: str) -> Any:
        if HAS_RUST_DSL and _rs_parse_dsl is not None:
            return _rs_parse_dsl(text)
        from planfile.dsl.parser import DSLParser as _PyDSLParser
        return _PyDSLParser().parse(text)


def parse_dsl(text: str) -> Any:
    """Parse a single DSL command string."""
    if HAS_RUST_DSL and _rs_parse_dsl is not None:
        return _rs_parse_dsl(text)
    from planfile.dsl.parser import DSLParser as _PyDSLParser
    return _PyDSLParser().parse(text)


def evaluate_filter(tickets: list[Any], criteria: dict[str, Any]) -> list[Any]:
    """Filter tickets matching all criteria (fast Rust-accelerated or pure Python)."""
    if not criteria:
        return tickets

    if HAS_RUST_DSL and _rs_evaluate_filter is not None:
        indices = _rs_evaluate_filter(tickets, criteria)
        return [tickets[i] for i in indices]

    # Pure Python fallback
    filtered = []
    for t in tickets:
        matches = True
        for k, v in criteria.items():
            expected = str(v).lower()
            actual = None
            if isinstance(t, dict):
                actual = t.get(k)
            else:
                actual = getattr(t, k, None)
            if hasattr(actual, "value"):
                actual = actual.value

            if isinstance(actual, (list, tuple)):
                if not any(str(item).lower() == expected for item in actual):
                    matches = False
                    break
            else:
                if str(actual).lower() != expected:
                    matches = False
                    break
        if matches:
            filtered.append(t)
    return filtered


__all__ = [
    "DSLParser",
    "parse_dsl",
    "evaluate_filter",
    "HAS_RUST_DSL",
]
