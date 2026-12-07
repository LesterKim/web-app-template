"""Promote the accepted image archive to a tagged development Cloud Run revision."""
import hashlib
import json
import os
import re
import subprocess
from pathlib import Path


def output(*command):
    return subprocess.check_output(command, text=True).strip()


def verified_target(service, tag, revision, image):
    targets = [entry for entry in service["status"]["traffic"] if entry.get("tag") == tag]
    if len(targets) != 1 or targets[0]["revisionName"] != revision["metadata"]["name"]:
        raise ValueError("Candidate tag does not route to the requested revision")
    actual = revision["status"]["imageDigest"].split("@")[-1]
    if actual != image.split("@")[1]:
        raise ValueError("Resolved Cloud Run image digest differs from the accepted image")
    return targets[0]["url"], service["status"]["url"]


def publish_archive(archive, registry, image, tag):
    with archive.open("rb") as contents:
        checksum = hashlib.file_digest(contents, "sha256").hexdigest()
    if checksum != os.environ["ACCEPTED_ARCHIVE_SHA256"]:
        raise ValueError("Downloaded archive differs from the archive used for deployment acceptance")
    subprocess.run(["docker", "load", "--input", archive], check=True)
    subprocess.run(["gcloud", "auth", "configure-docker", registry, "--quiet"], check=True)
    tagged = f"{image}:{tag}"
    subprocess.run(["docker", "tag", os.environ["WEB_IMAGE"], tagged], check=True)
    subprocess.run(["docker", "push", tagged], check=True)
    digests = json.loads(output("docker", "image", "inspect", "--format", "{{json .RepoDigests}}", tagged))
    pinned = [name for name in digests if re.fullmatch(re.escape(image) + r"@sha256:[0-9a-f]{64}", name)]
    if len(pinned) != 1:
        raise ValueError("Expected one registry digest for the pushed image")
    return pinned[0]


def main():
    project = os.environ["DEVELOPMENT_PROJECT"]
    region = os.environ["DEVELOPMENT_REGION"]
    service = os.environ["DEVELOPMENT_SERVICE"]
    repository = os.environ["DEVELOPMENT_REPOSITORY"]
    registry = f"{region}-docker.pkg.dev"
    # The compact suffix fits even a maximum-length Cloud Run service name.
    run = f'{os.environ["GITHUB_RUN_ID"]}-{os.environ["GITHUB_RUN_ATTEMPT"]}'
    tag = "rc-" + hashlib.sha256(run.encode()).hexdigest()[:10]
    archive = Path(os.environ["RUNNER_TEMP"]) / "web.tar"
    image = publish_archive(archive, registry, f"{registry}/{project}/{repository}/{service}", tag)
    target = [f"--project={project}", f"--region={region}"]
    subprocess.run(["gcloud", "run", "services", "update", service, *target, "--quiet",
                    f"--image={image}", f"--revision-suffix={tag}", f"--tag={tag}", "--no-traffic"], check=True)
    revision_name = f"{service}-{tag}"
    revision = json.loads(output("gcloud", "run", "revisions", "describe", revision_name, *target, "--format=json"))
    deployed = json.loads(output("gcloud", "run", "services", "describe", service, *target, "--format=json"))
    url, audience = verified_target(deployed, tag, revision, image)
    print(f"Verified revision {revision_name} serves {image} at {url}")
    with Path(os.environ["GITHUB_OUTPUT"]).open("a") as results:
        print(f"candidate_url={url}", f"audience={audience}", sep="\n", file=results)


if __name__ == "__main__":
    main()
