#!/usr/bin/env python3
"""
NeuroLang Cost Tracker — Monitor AI Agent API Spend

Tracks costs across OpenAI, Anthropic, and local model usage.
Budget cap: $1,000 (configurable).

Usage:
    python scripts/cost_tracker.py --add anthropic 0.50 "Phase 2 parser generation"
    python scripts/cost_tracker.py --status
    python scripts/cost_tracker.py --period today
    python scripts/cost_tracker.py --export costs.csv
"""

import argparse
import csv
import json
import sys
import time
from dataclasses import dataclass, asdict
from pathlib import Path

COST_FILE = Path("agents/logs/costs.json")
BUDGET_CAP = 1000.00  # USD


@dataclass
class CostEntry:
    timestamp: str
    provider: str  # anthropic, openai, local
    amount: float
    description: str
    component: str  # lexer, parser, consciousness, etc.


def load_costs() -> list[dict]:
    if COST_FILE.exists():
        return json.loads(COST_FILE.read_text())
    return []


def save_costs(entries: list[dict]):
    COST_FILE.parent.mkdir(parents=True, exist_ok=True)
    COST_FILE.write_text(json.dumps(entries, indent=2))


def add_cost(provider: str, amount: float, description: str, component: str = "general"):
    entries = load_costs()
    entry = CostEntry(
        timestamp=time.strftime("%Y-%m-%dT%H:%M:%SZ", time.gmtime()),
        provider=provider,
        amount=amount,
        description=description,
        component=component,
    )
    entries.append(asdict(entry))
    save_costs(entries)

    total = sum(e["amount"] for e in entries)
    remaining = BUDGET_CAP - total
    print(f"  Added: ${amount:.2f} ({provider}) — {description}")
    print(f"  Total spent: ${total:.2f} / ${BUDGET_CAP:.2f}")
    print(f"  Remaining:   ${remaining:.2f}")

    if total > BUDGET_CAP * 0.8:
        print(f"\n  ⚠️  WARNING: {total / BUDGET_CAP * 100:.0f}% of budget used!")
    if total >= BUDGET_CAP:
        print(f"\n  🛑 BUDGET CAP REACHED. Switch to local models only.")


def show_status():
    entries = load_costs()
    total = sum(e["amount"] for e in entries)

    by_provider = {}
    by_component = {}
    for e in entries:
        by_provider[e["provider"]] = by_provider.get(e["provider"], 0) + e["amount"]
        by_component[e["component"]] = by_component.get(e["component"], 0) + e["amount"]

    print(f"⚡ NeuroLang Cost Tracker")
    print(f"  Budget:    ${BUDGET_CAP:.2f}")
    print(f"  Spent:     ${total:.2f} ({total / BUDGET_CAP * 100:.1f}%)")
    print(f"  Remaining: ${BUDGET_CAP - total:.2f}")
    print(f"  Entries:   {len(entries)}")
    print()

    if by_provider:
        print("  By Provider:")
        for p, a in sorted(by_provider.items(), key=lambda x: -x[1]):
            print(f"    {p:12s} ${a:.2f}")
        print()

    if by_component:
        print("  By Component:")
        for c, a in sorted(by_component.items(), key=lambda x: -x[1]):
            print(f"    {c:12s} ${a:.2f}")


def export_csv(path: str):
    entries = load_costs()
    with open(path, "w", newline="") as f:
        writer = csv.DictWriter(f, fieldnames=["timestamp", "provider", "amount", "description", "component"])
        writer.writeheader()
        writer.writerows(entries)
    print(f"  Exported {len(entries)} entries to {path}")


def main():
    parser = argparse.ArgumentParser(description="NeuroLang Cost Tracker")
    parser.add_argument("--add", nargs=3, metavar=("PROVIDER", "AMOUNT", "DESC"), help="Add cost entry")
    parser.add_argument("--component", default="general", help="Component name for --add")
    parser.add_argument("--status", action="store_true", help="Show cost status")
    parser.add_argument("--export", type=str, help="Export to CSV")
    args = parser.parse_args()

    if args.add:
        provider, amount, desc = args.add
        add_cost(provider, float(amount), desc, args.component)
    elif args.status:
        show_status()
    elif args.export:
        export_csv(args.export)
    else:
        show_status()


if __name__ == "__main__":
    main()
