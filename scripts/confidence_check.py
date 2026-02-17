#!/usr/bin/env python3
"""
NeuroLang Confidence Check Script

Calculates a confidence score for a component based on the scoring rubric
in agents/config/thresholds.yaml. Used by agents after each sprint and
by CI/CD as a merge gate.

Usage:
    # Check a specific component
    python scripts/confidence_check.py --component parser --threshold 0.90

    # Check all components
    python scripts/confidence_check.py --all --threshold 0.85

    # CI mode (exit code 1 if below threshold)
    python scripts/confidence_check.py --ci --threshold 0.85

    # Show rubric only
    python scripts/confidence_check.py --show-rubric
"""

import argparse
import json
import os
import subprocess
import sys
import time
from dataclasses import dataclass, field
from pathlib import Path

import yaml


# ── Data Classes ───────────────────────────────────────────

@dataclass
class CriterionResult:
    name: str
    weight: float
    passed: bool
    value: float  # 0.0–1.0
    detail: str = ""

    @property
    def weighted_score(self) -> float:
        return self.value * self.weight


@dataclass
class ConfidenceReport:
    component: str
    timestamp: str
    criteria: list[CriterionResult] = field(default_factory=list)

    @property
    def overall_score(self) -> float:
        if not self.criteria:
            return 0.0
        return sum(c.weighted_score for c in self.criteria)

    @property
    def pass_count(self) -> int:
        return sum(1 for c in self.criteria if c.passed)

    def to_dict(self) -> dict:
        return {
            "component": self.component,
            "timestamp": self.timestamp,
            "overall_confidence": round(self.overall_score, 4),
            "criteria": [
                {
                    "name": c.name,
                    "weight": c.weight,
                    "passed": c.passed,
                    "value": round(c.value, 4),
                    "weighted": round(c.weighted_score, 4),
                    "detail": c.detail,
                }
                for c in self.criteria
            ],
        }


# ── Criterion Checkers ─────────────────────────────────────

def check_compiles_clean(component: str) -> CriterionResult:
    """Check if code compiles without warnings."""
    result = CriterionResult(
        name="compiles_clean", weight=0.25, passed=False, value=0.0
    )

    # Rust check
    rust_src = Path("src")
    if rust_src.exists():
        try:
            proc = subprocess.run(
                ["cargo", "check", "--message-format=json"],
                capture_output=True, text=True, timeout=120,
            )
            warnings = sum(
                1 for line in proc.stdout.splitlines()
                if '"level":"warning"' in line
            )
            if proc.returncode == 0 and warnings == 0:
                result.passed = True
                result.value = 1.0
                result.detail = "Rust: compiles clean, 0 warnings"
            elif proc.returncode == 0:
                result.passed = False
                result.value = 0.5
                result.detail = f"Rust: compiles but {warnings} warning(s)"
            else:
                result.detail = "Rust: compilation failed"
        except (FileNotFoundError, subprocess.TimeoutExpired) as e:
            result.detail = f"Rust: cargo not available ({e})"

    # Python check
    python_src = Path("neurolang")
    if python_src.exists():
        try:
            proc = subprocess.run(
                ["ruff", "check", "neurolang/", "--statistics"],
                capture_output=True, text=True, timeout=60,
            )
            if proc.returncode == 0:
                result.passed = True
                result.value = 1.0
                result.detail += " | Python: ruff clean"
            else:
                issues = len(proc.stdout.strip().splitlines())
                result.value = max(0.0, 1.0 - (issues * 0.05))
                result.detail += f" | Python: {issues} ruff issues"
        except FileNotFoundError:
            result.detail += " | Python: ruff not installed"

    # If neither exists, we're running before code is written
    if not rust_src.exists() and not python_src.exists():
        result.detail = "No source code found (pre-implementation)"
        result.value = 0.0

    return result


def check_tests_pass(component: str) -> CriterionResult:
    """Check test pass rate."""
    result = CriterionResult(
        name="tests_pass", weight=0.30, passed=False, value=0.0
    )

    # Run pytest
    test_dir = Path("tests")
    if not test_dir.exists():
        result.detail = "No tests directory found"
        return result

    try:
        proc = subprocess.run(
            ["pytest", f"tests/test_{component}.py", "-v", "--tb=no", "-q"],
            capture_output=True, text=True, timeout=300,
        )
        output = proc.stdout

        # Parse pytest summary line: "X passed, Y failed"
        for line in output.splitlines():
            if "passed" in line:
                parts = line.split()
                passed = 0
                failed = 0
                for i, part in enumerate(parts):
                    if part == "passed" or part == "passed,":
                        passed = int(parts[i - 1])
                    if part == "failed" or part == "failed,":
                        failed = int(parts[i - 1])

                total = passed + failed
                if total > 0:
                    ratio = passed / total
                    result.value = ratio
                    result.passed = ratio >= 0.95
                    result.detail = f"{passed}/{total} tests passed ({ratio:.1%})"
                break

        if result.detail == "":
            result.detail = "Could not parse pytest output"

    except FileNotFoundError:
        result.detail = "pytest not installed"
    except subprocess.TimeoutExpired:
        result.detail = "Tests timed out (>300s)"

    return result


def check_spec_compliance(component: str) -> CriterionResult:
    """Check specification compliance (heuristic: look for spec markers)."""
    result = CriterionResult(
        name="spec_compliance", weight=0.25, passed=False, value=0.0
    )

    # Count TODO(SPEC) or FIXME(SPEC) markers — these indicate spec deviations
    spec_violations = 0
    source_dirs = [Path("src"), Path("neurolang")]

    for src_dir in source_dirs:
        if not src_dir.exists():
            continue
        for file_path in src_dir.rglob("*"):
            if file_path.suffix in (".rs", ".py") and file_path.is_file():
                try:
                    content = file_path.read_text(encoding="utf-8")
                    spec_violations += content.count("TODO(SPEC)")
                    spec_violations += content.count("FIXME(SPEC)")
                    spec_violations += content.count("DEVIATES_FROM_SPEC")
                except (UnicodeDecodeError, PermissionError):
                    continue

    if spec_violations == 0:
        result.passed = True
        result.value = 1.0
        result.detail = "No spec deviation markers found"
    else:
        result.value = max(0.0, 1.0 - (spec_violations * 0.1))
        result.detail = f"{spec_violations} spec deviation marker(s) found"

    return result


def check_no_dirty_markers(component: str) -> CriterionResult:
    """Check for TODO/FIXME (except TODO(RESEARCH))."""
    result = CriterionResult(
        name="no_dirty_markers", weight=0.10, passed=False, value=0.0
    )

    dirty_count = 0
    research_count = 0
    source_dirs = [Path("src"), Path("neurolang")]

    for src_dir in source_dirs:
        if not src_dir.exists():
            continue
        for file_path in src_dir.rglob("*"):
            if file_path.suffix in (".rs", ".py") and file_path.is_file():
                try:
                    for i, line in enumerate(file_path.read_text().splitlines(), 1):
                        if "TODO(RESEARCH)" in line:
                            research_count += 1
                        elif "TODO" in line or "FIXME" in line:
                            dirty_count += 1
                except (UnicodeDecodeError, PermissionError):
                    continue

    if dirty_count == 0:
        result.passed = True
        result.value = 1.0
        result.detail = f"Clean. {research_count} TODO(RESEARCH) markers (allowed)."
    else:
        result.value = max(0.0, 1.0 - (dirty_count * 0.1))
        result.detail = f"{dirty_count} dirty TODO/FIXME markers. {research_count} RESEARCH (ok)."

    return result


def check_documentation(component: str) -> CriterionResult:
    """Check documentation exists and is non-empty."""
    result = CriterionResult(
        name="documentation_complete", weight=0.10, passed=False, value=0.0
    )

    required_docs = ["README.md", "MANIFESTO.md"]
    found = 0

    for doc in required_docs:
        path = Path(doc)
        if path.exists() and path.stat().st_size > 100:
            found += 1

    ratio = found / len(required_docs) if required_docs else 0
    result.value = ratio
    result.passed = ratio >= 0.8
    result.detail = f"{found}/{len(required_docs)} required docs present"

    return result


# ── Main Runner ────────────────────────────────────────────

def run_confidence_check(component: str) -> ConfidenceReport:
    """Run all criteria checks for a component."""
    report = ConfidenceReport(
        component=component,
        timestamp=time.strftime("%Y-%m-%dT%H:%M:%SZ", time.gmtime()),
    )

    report.criteria = [
        check_compiles_clean(component),
        check_tests_pass(component),
        check_spec_compliance(component),
        check_no_dirty_markers(component),
        check_documentation(component),
    ]

    return report


def load_thresholds() -> dict:
    """Load thresholds from config file."""
    config_path = Path("agents/config/thresholds.yaml")
    if config_path.exists():
        with open(config_path) as f:
            return yaml.safe_load(f)
    return {"defaults": {"minimum_confidence": 0.90, "warning_threshold": 0.85}}


def print_report(report: ConfidenceReport, threshold: float) -> None:
    """Pretty-print the confidence report."""
    score = report.overall_score
    status = "✅ PASS" if score >= threshold else "❌ FAIL"

    print(f"\n{'='*60}")
    print(f"  NeuroLang Confidence Report — {report.component}")
    print(f"{'='*60}")
    print(f"  Timestamp: {report.timestamp}")
    print(f"  Overall:   {score:.1%}  {status}  (threshold: {threshold:.0%})")
    print(f"{'─'*60}")

    for c in report.criteria:
        icon = "✓" if c.passed else "✗"
        print(f"  {icon} {c.name:<25} {c.value:.1%} × {c.weight:.0%} = {c.weighted_score:.1%}")
        if c.detail:
            print(f"    └─ {c.detail}")

    print(f"{'='*60}\n")


def show_rubric() -> None:
    """Print the scoring rubric."""
    config = load_thresholds()
    print("\n  NeuroLang Confidence Scoring Rubric")
    print("  " + "─" * 40)
    for criterion in config.get("scoring", {}).get("criteria", []):
        print(f"  {criterion['name']:<25} weight={criterion['weight']:.0%}  ({criterion['type']})")
        print(f"    {criterion['description']}")
    print()


# ── CLI ────────────────────────────────────────────────────

def main():
    parser = argparse.ArgumentParser(description="NeuroLang Confidence Check")
    parser.add_argument("--component", type=str, help="Component to check")
    parser.add_argument("--all", action="store_true", help="Check all components")
    parser.add_argument("--threshold", type=float, default=0.90, help="Minimum confidence (default: 0.90)")
    parser.add_argument("--ci", action="store_true", help="CI mode: exit 1 if below threshold")
    parser.add_argument("--json", action="store_true", help="Output as JSON")
    parser.add_argument("--show-rubric", action="store_true", help="Show scoring rubric")

    args = parser.parse_args()

    if args.show_rubric:
        show_rubric()
        return

    components = ["lexer", "parser", "type_checker", "codegen",
                  "consciousness_runtime", "memory_system"]

    if args.component:
        components = [args.component]
    elif not args.all:
        print("Specify --component <name> or --all")
        sys.exit(1)

    all_pass = True
    reports = []

    for component in components:
        report = run_confidence_check(component)
        reports.append(report)

        if args.json:
            print(json.dumps(report.to_dict(), indent=2))
        else:
            print_report(report, args.threshold)

        if report.overall_score < args.threshold:
            all_pass = False

    if args.ci and not all_pass:
        print("❌ Confidence gate FAILED. Merge blocked.")
        sys.exit(1)
    elif args.ci:
        print("✅ Confidence gate PASSED.")


if __name__ == "__main__":
    main()
