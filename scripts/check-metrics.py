"""Compare measured coverage or mutation results with the repository high-water mark."""

import argparse
import json
from fractions import Fraction
from pathlib import Path

QUALITY = Path(__file__).resolve().parents[1] / "quality"


def coverage(report):
    totals = report["data"][0]["totals"]
    return {name: [totals[name]["covered"], totals[name]["count"]] for name in ("lines", "branches")}


def mutation(report):
    if report["timeout"] or report["total_mutants"] != sum(
        report[key] for key in ("caught", "missed", "unviable", "timeout")
    ):
        raise ValueError("incomplete or timed-out mutation run")
    return {"mutants": [report["caught"], report["caught"] + report["missed"]]}


def fraction(counts):
    covered, total = counts
    if not 0 <= covered <= total or total <= 0:
        raise ValueError(f"no measurable items or invalid counts: {counts}")
    return Fraction(covered, total)


def main():
    command = argparse.ArgumentParser(description=__doc__)
    command.add_argument("metric", choices=["coverage", "mutation"])
    command.add_argument("report", type=Path)
    command.add_argument("--baseline-directory", type=Path, default=QUALITY,
                         help="directory containing pipeline-generated baselines")
    command.add_argument("--record", action="store_true", help="record a passing measurement")
    arguments = command.parse_args()
    baseline = arguments.baseline_directory / (arguments.metric + ".json")
    current = {"coverage": coverage, "mutation": mutation}[arguments.metric](
        json.loads(arguments.report.read_text())
    )
    if not baseline.exists() and not arguments.record:
        command.exit(1, f"Missing {baseline}. Initialize it with a measured report and --record.\n")
    previous = json.loads(baseline.read_text()) if baseline.exists() else {}
    for name, counts in current.items():
        measured = fraction(counts)
        print(f"{name}: {counts[0]}/{counts[1]} ({float(measured):.2%})")
        if previous and measured < fraction(previous[name]):
            command.exit(1, f"{name} regressed below the previous {previous[name]}\n")
    if arguments.record:
        baseline.parent.mkdir(parents=True, exist_ok=True)
        baseline.write_text(json.dumps(current, indent=2) + "\n")


if __name__ == "__main__":
    main()
