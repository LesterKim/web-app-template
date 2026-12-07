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

    def test_a_regression_cannot_be_written_as_a_new_baseline(self):
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            baseline = root / "mutation.json"
            baseline.write_text(json.dumps({"mutants": [2, 2]}))
            report = root / "outcomes.json"
            report.write_text(json.dumps({"caught": 2, "missed": 1, "unviable": 1, "timeout": 0, "total_mutants": 4}))
            result = subprocess.run(
                [
                    sys.executable, str(SCRIPTS / "check-metrics.py"), "mutation", str(report),
                    "--baseline-directory", str(root), "--record",
                ],
                capture_output=True, text=True,
            )

            self.assertEqual(result.returncode, 1, result.stderr)
            self.assertIn("regressed below the previous", result.stderr)
            self.assertEqual(json.loads(baseline.read_text()), {"mutants": [2, 2]})


if __name__ == "__main__":
    unittest.main(verbosity=2)
