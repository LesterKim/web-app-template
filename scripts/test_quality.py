"""Regression cases for the enforcement rules in A3, A5, A6 and A13."""

import json
import runpy
import subprocess
import sys
import tempfile
import unittest
from pathlib import Path

SCRIPTS = Path(__file__).resolve().parent
repository = runpy.run_path(str(SCRIPTS / "check-repository.py"))
scope = runpy.run_path(str(SCRIPTS / "check-scope.py"))


def check_measurement(directory, metric, report, *options):
    report_path = Path(directory) / "report.json"
    report_path.write_text(json.dumps(report))
    return subprocess.run(
        [sys.executable, str(SCRIPTS / "check-metrics.py"), metric, str(report_path),
         "--baseline-directory", directory, *options],
        capture_output=True, text=True,
    )


class RepositoryQuality(unittest.TestCase):
    def test_inner_package_rejects_a_renamed_optional_runtime_dependency(self):
        dependency = {"name": "tokio", "rename": "tasks", "kind": None, "optional": True}
        root = repository["ROOT"]
        package = {
            "name": "greetings", "manifest_path": str(root / "greetings/Cargo.toml"),
            "dependencies": [dependency],
        }
        policy = {"greetings": {"path": "greetings", "workspace_dependencies": [], "framework_free": True}}

        errors = list(repository["dependency_errors"]([package], policy))

        self.assertEqual(errors, ["greetings: forbidden normal dependency on tokio"])

    def test_scenario_needs_its_own_registered_citation(self):
        with tempfile.TemporaryDirectory() as directory:
            feature = Path(directory) / "sample.feature"
            feature.write_text("@source:decision\nFeature: Reading\n  Sources: decision\n  Scenario: Read\n")
            errors = list(repository["feature_errors"](feature, {"decision": {}}))

        self.assertTrue(any("add a scenario @source tag" in error for error in errors), errors)

    def test_path_claims_stop_at_the_next_heading(self):
        body = "## Allowed paths\n- `greetings/**`\n## Demonstration\n- `quality/**`"
        claims = scope["claimed_paths"](body)

        self.assertEqual(claims, ["greetings/**"])

    def test_a_single_star_cannot_claim_a_nested_directory(self):
        errors = list(scope["scope_errors"](
            ["greetings/entities/src/lib.rs"], ["greetings/*"],
            {"contexts": {"greetings": ["greetings/**"]}},
        ))

        self.assertEqual(errors, ["greetings/entities/src/lib.rs is outside the task's declared paths"])

    def test_first_coverage_measurement_reports_both_counts_without_writing_a_floor(self):
        with tempfile.TemporaryDirectory() as directory:
            totals = {"lines": {"covered": 3, "count": 4}, "branches": {"covered": 1, "count": 2}}
            result = check_measurement(directory, "coverage", {"data": [{"totals": totals}]})

            self.assertEqual(result.returncode, 0, result.stderr)
            self.assertIn("lines: 3/4", result.stdout)
            self.assertIn("branches: 1/2", result.stdout)
            self.assertFalse((Path(directory) / "coverage.json").exists())

    def test_first_mutation_measurement_requires_a_testable_mutant(self):
        with tempfile.TemporaryDirectory() as directory:
            report = {"caught": 0, "missed": 0, "unviable": 2, "timeout": 0, "total_mutants": 2}
            result = check_measurement(directory, "mutation", report, "--record")

            self.assertNotEqual(result.returncode, 0)
            self.assertFalse((Path(directory) / "mutation.json").exists())

    def test_a_regression_cannot_be_written_as_a_new_baseline(self):
        with tempfile.TemporaryDirectory() as directory:
            baseline = Path(directory) / "mutation.json"
            baseline.write_text(json.dumps({"mutants": [2, 2]}))
            report = {"caught": 2, "missed": 1, "unviable": 1, "timeout": 0, "total_mutants": 4}
            result = check_measurement(directory, "mutation", report, "--record")

            self.assertEqual(result.returncode, 1, result.stderr)
            self.assertIn("regressed below the previous", result.stderr)
            self.assertEqual(json.loads(baseline.read_text()), {"mutants": [2, 2]})


if __name__ == "__main__":
    unittest.main(verbosity=2)
