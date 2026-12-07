"""Verify a development smoke request can reach only the accepted revision."""
import os
import runpy
import tempfile
import unittest
from pathlib import Path
from unittest.mock import patch


class DevelopmentRelease(unittest.TestCase):
    def setUp(self):
        self.release = runpy.run_path(str(Path(__file__).with_name("release-development.py")))
        self.select = self.release["verified_target"]
        self.image = "example.invalid/greeting@sha256:" + "a" * 64
        self.service = {"status": {"url": "https://service.run.app", "traffic": [
            {"revisionName": "previous", "percent": 100},
            {"tag": "candidate-123", "revisionName": "greeting-2", "url": "https://candidate.run.app"},
        ]}}
        self.revision = {"metadata": {"name": "greeting-2"}, "status": {"imageDigest": self.image}}

    def test_rejects_a_different_archive_before_touching_the_registry(self):
        with tempfile.TemporaryDirectory() as temporary:
            archive = Path(temporary) / "web.tar"
            archive.write_bytes(b"different image")
            with patch.dict(os.environ, {"ACCEPTED_ARCHIVE_SHA256": "0" * 64}), patch("subprocess.run") as run:
                with self.assertRaisesRegex(ValueError, "archive"):
                    self.release["publish_archive"](archive, "registry", "image", "candidate-123")
                run.assert_not_called()

    def test_uses_candidate_url_and_service_audience(self):
        target, audience = self.select(self.service, "candidate-123", self.revision, self.image)
        self.assertEqual((target, audience), ("https://candidate.run.app", "https://service.run.app"))

    def test_rejects_a_revision_serving_an_older_image(self):
        self.revision["status"]["imageDigest"] = "sha256:" + "b" * 64
        with self.assertRaisesRegex(ValueError, "digest"):
            self.select(self.service, "candidate-123", self.revision, self.image)

    def test_rejects_a_tag_pointing_to_another_revision(self):
        self.service["status"]["traffic"][1]["revisionName"] = "old"
        with self.assertRaisesRegex(ValueError, "revision"):
            self.select(self.service, "candidate-123", self.revision, self.image)


if __name__ == "__main__":
    unittest.main(verbosity=2)
