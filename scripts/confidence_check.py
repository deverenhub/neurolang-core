#!/usr/bin/env python3
"""
NeuroLang Confidence Check — Automated Quality Gate

Validates a component against the 90% confidence threshold.
Used by AI agents and humans before merging code.

Usage:
    python scripts/confidence_check.py --component lexer
    python scripts/confidence_check.py --component all --threshold 0.85
"""

import argparse
import json
import subprocess
import sys
import time
from dataclasses import dataclass, asdict
from pathlib import Path


@dataclass
class ConfidenceReport:
    component: str
    timestamp: str
    compiles: bool
    tests_total: int
    tests_passed: int
    tests_failed: int
    warnings: int
    test_pass_rate: float
    confidence_score: float
    meets_threshold: bool
    threshold: float
    details: dict


def run_cargo_test(filter_str: str = "") -> dict:
    """Run cargo test and parse results."""
    cmd = ["cargo", "test", "--lib"]
    if filter_str:
        cmd.extend(["--", filter_str])

    result = subprocess.run(cmd, capture_output=True, text=True, timeout=120)
    output = result.stdout + result.stderr

    # Parse test results
    total = passed = failed = 0
    for line in output.split("\n"):
        if "test result:" in line:
            parts = line.split()
            for i, p in enumerate(parts):
                if p == "passed;":
                    passed = int(parts[i - 1])
                if p == "failed;":
                    failed = int(parts[i - 1])
            total = passed + failed

    # Count warnings
    warnings = output.count("warning:")

    return {
        "total": total,
        "passed": passed,
        "failed": failed,
        "warnings": warnings,
        "compiles": result.returncode == 0 or "test result:" in output,
        "output": output,
    }


def run_cargo_check() -> dict:
    """Run cargo check for compilation verification."""
    result = subprocess.run(
        ["cargo", "check", "--all-targets"],
        capture_output=True, text=True, timeout=120,
    )
    warnings = (result.stdout + result.stderr).count("warning:")
    return {
        "compiles": result.returncode == 0,
        "warnings": warnings,
    }


# Component → test filter mapping
COMPONENT_FILTERS = {
    "lexer": "lexer::",
    "parser": "parser::",
    "types": "types::",
    "codegen": "codegen::",
    "consciousness": "consciousness::",
    "memory": "memory::",
    "sensory": "sensory::",
    "rlm": "rlm::",
    "backends": "backends::",
    "all": "",
}


def calculate_confidence(check: dict, test: dict) -> float:
    """
    Confidence = weighted average of:
      - Compiles without errors:  30%
      - Test pass rate:           40%
      - Low warning count:        20%
      - Documentation complete:   10% (stub: always passes)
    """
    compile_score = 1.0 if check["compiles"] else 0.0

    if test["total"] > 0:
        test_score = test["passed"] / test["total"]
    else:
        test_score = 0.0

    # Warnings: 0 = 1.0, 5+ = 0.5, 10+ = 0.0
    warning_count = check["warnings"] + test["warnings"]
    warning_score = max(0.0, 1.0 - (warning_count * 0.1))

    doc_score = 1.0  # TODO: Check for doc comments

    confidence = (
        compile_score * 0.30
        + test_score * 0.40
        + warning_score * 0.20
        + doc_score * 0.10
    )
    return round(confidence, 4)


def main():
    parser = argparse.ArgumentParser(description="NeuroLang Confidence Check")
    parser.add_argument(
        "--component",
        choices=list(COMPONENT_FILTERS.keys()),
        default="all",
        help="Component to check",
    )
    parser.add_argument(
        "--threshold",
        type=float,
        default=0.90,
        help="Minimum confidence score (default: 0.90)",
    )
    parser.add_argument(
        "--json",
        action="store_true",
        help="Output as JSON",
    )
    parser.add_argument(
        "--save",
        type=str,
        help="Save report to file",
    )
    args = parser.parse_args()

    filter_str = COMPONENT_FILTERS[args.component]

    # Run checks
    print(f"⚡ Confidence check: {args.component}")
    print(f"  Threshold: {args.threshold * 100:.0f}%")
    print()

    print("  Checking compilation...")
    check = run_cargo_check()

    print("  Running tests...")
    test = run_cargo_test(filter_str)

    # Calculate confidence
    confidence = calculate_confidence(check, test)

    report = ConfidenceReport(
        component=args.component,
        timestamp=time.strftime("%Y-%m-%dT%H:%M:%SZ", time.gmtime()),
        compiles=check["compiles"],
        tests_total=test["total"],
        tests_passed=test["passed"],
        tests_failed=test["failed"],
        warnings=check["warnings"] + test["warnings"],
        test_pass_rate=round(test["passed"] / max(test["total"], 1), 4),
        confidence_score=confidence,
        meets_threshold=confidence >= args.threshold,
        threshold=args.threshold,
        details={
            "compile_score": 1.0 if check["compiles"] else 0.0,
            "test_score": round(test["passed"] / max(test["total"], 1), 4),
            "warning_score": round(max(0.0, 1.0 - ((check["warnings"] + test["warnings"]) * 0.1)), 4),
        },
    )

    if args.json:
        print(json.dumps(asdict(report), indent=2))
    else:
        print(f"  Compiles:     {'✓' if report.compiles else '✗'}")
        print(f"  Tests:        {report.tests_passed}/{report.tests_total} passed")
        print(f"  Warnings:     {report.warnings}")
        print(f"  Pass rate:    {report.test_pass_rate * 100:.1f}%")
        print()
        status = "✓ PASS" if report.meets_threshold else "✗ FAIL"
        color = "\033[32m" if report.meets_threshold else "\033[31m"
        print(f"  {color}Confidence: {report.confidence_score * 100:.1f}% {status}\033[0m")
        print(f"  Threshold:  {report.threshold * 100:.0f}%")

    if args.save:
        Path(args.save).parent.mkdir(parents=True, exist_ok=True)
        with open(args.save, "w") as f:
            json.dump(asdict(report), f, indent=2)
        print(f"\n  Report saved: {args.save}")

    sys.exit(0 if report.meets_threshold else 1)


if __name__ == "__main__":
    main()
