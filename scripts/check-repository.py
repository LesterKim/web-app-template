"""Check dependency directions, project vocabulary, citations, and private-file hygiene."""

import json
import re
import subprocess
import sys
import tomllib
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
ABBREVIATIONS = {
    "ctx", "param", "params", "arg", "args", "spec", "specs", "config", "configs",
    "repo", "repos", "app", "apps", "docs", "env", "envs"
}
WORDS = re.compile(r"[A-Z]+(?=[A-Z][a-z]|[^a-zA-Z]|$)|[A-Z]?[a-z]+")
# Ignore comments and string literals when scanning Rust and TypeScript identifiers.
CODE_TOKENS = re.compile(
    r'//[^\n]*|/\*[\s\S]*?\*/|r(?P<hashes>\#+)"[\s\S]*?"(?P=hashes)'
    r'|"(?:\\.|[^"\\])*"|\x60(?:\\.|[^\x60\\])*\x60|\b[A-Za-z_][A-Za-z_0-9]*'
)


def git_paths(*arguments):
    result = subprocess.check_output(["git", "ls-files", "-z", *arguments], cwd=ROOT)
    return [Path(name.decode()) for name in result.split(b"\0") if name]


def architecture_errors():
    with (ROOT / "architecture.toml").open("rb") as source:
        policy = tomllib.load(source)
    metadata = subprocess.check_output(
        ["cargo", "metadata", "--locked", "--no-deps", "--format-version", "1"], cwd=ROOT
    )
    packages = json.loads(metadata)["packages"]
    yield from dependency_errors(packages, policy["packages"])


def dependency_errors(packages, rules):
    missing = rules.keys() - {p["name"] for p in packages}
    for name in sorted(missing):
        yield f"{name}: package required by architecture.toml is missing"
    package_paths = {str(Path(p["manifest_path"]).parent): p["name"] for p in packages}
    for package in packages:
        name = package["name"]
        if name not in rules:
            yield f"{name}: register the package in architecture.toml"
            continue
        rule = rules[name]
        path = Path(package["manifest_path"]).parent.relative_to(ROOT)
        if path != Path(rule["path"]):
            yield f"{name}: expected package at {rule['path']}, found {path}"
        for dependency in package["dependencies"]:
            if dependency["kind"] == "dev":
                continue
            local = package_paths.get(dependency.get("path"))
            if local and local in rule["workspace_dependencies"]:
                continue
            if local or dependency.get("path") or rule.get("framework_free"):
                yield f"{name}: forbidden {dependency['kind'] or 'normal'} dependency on {dependency['name']}"


def short_words(identifier):
    return {word.lower() for word in WORDS.findall(identifier)} & ABBREVIATIONS


def vocabulary_errors(paths):
    with (ROOT / "quality/naming-exceptions.toml").open("rb") as source:
        exceptions = tomllib.load(source)
    for path in paths:
        if not (ROOT / path).is_file() or (ROOT / path).is_symlink():
            continue
        for component in [*path.parents, path]:
            if short_words(component.name) and str(component) not in exceptions["paths"]:
                yield f"{path}: spell out the path component {component.name}"
        if path.suffix in {".rs", ".ts"}:
            yield from identifier_errors(path, exceptions["identifiers"].get(str(path), []))
        if path.suffix == ".feature":
            for number, line in enumerate((ROOT / path).read_text().splitlines(), 1):
                if line.lstrip().startswith("@") and short_words(line):
                    yield f"{path}:{number}: spell out abbreviated words in tags"


def identifier_errors(path, exceptions):
    source = (ROOT / path).read_text()
    for match in CODE_TOKENS.finditer(source):
        name = match.group(0)
        if not name.isidentifier() or name in exceptions or not short_words(name):
            continue
        # These spellings belong to Rust's standard library and macros.
        if name == "env" and (
            source[match.end():].startswith(("!", "::"))
            or source[:match.start()].endswith("std::")
        ):
            continue
        line = source.count("\n", 0, match.start()) + 1
        yield f"{path}:{line}: spell out {name}"


def feature_errors(path, sources):
    tags = []
    cites_feature = False
    scenarios = 0
    for number, raw_line in enumerate((ROOT / path).read_text().splitlines(), 1):
        line = raw_line.strip()
        if not line or line.startswith("#"):
            continue
        if line.startswith("@"):
            tags.extend(line.split())
            continue
        if line.startswith(("Scenario:", "Scenario Outline:", "Example:", "Scenario Template:")):
            scenarios += 1
            citations = [tag.removeprefix("@source:") for tag in tags if tag.startswith("@source:")]
            if not citations:
                yield f"{path}:{number}: add a scenario @source tag"
            for citation in citations:
                if citation not in sources:
                    yield f"{path}:{number}: unknown source {citation}"
        if scenarios == 0 and line.startswith("Sources:") and line.removeprefix("Sources:").strip():
            cites_feature = True
        tags.clear()
    if not cites_feature or not scenarios:
        yield f"{path}: expected a feature with Sources: in its description and at least one scenario"


def specification_errors():
    with (ROOT / "specifications/sources.toml").open("rb") as registry:
        sources = tomllib.load(registry)["sources"]
    for name, source in sources.items():
        document = source.get("document", "")
        if document.startswith(("documentation/", "specifications/")) and not (ROOT / document).is_file():
            yield f"specifications/sources.toml: {name} references missing {document}"
        if not all(source.get(key, "").strip() for key in ("document", "section")):
            yield f"specifications/sources.toml: {name} needs a document and section"
    features = sorted((ROOT / "specifications/features").rglob("*.feature"))
    if not features:
        yield "specifications/features: no executable specifications found"
    for path in features:
        yield from feature_errors(path.relative_to(ROOT), sources)


def private_file_errors(tracked):
    private_key = re.compile(rb"-----BEGIN (?:[A-Z0-9]+ )*PRIVATE KEY-----")
    for path in tracked:
        environment_file = path.name == ".env" or (
            path.name.startswith(".env.") and path.suffix not in {".example", ".sample", ".template"}
        )
        if environment_file or path.suffix in {".p12", ".pfx", ".tfstate"} or ".tfstate." in path.name:
            yield f"{path}: private configuration or key material cannot be tracked"
            continue
        source = ROOT / path
        if source.is_file() and not source.is_symlink():
            with source.open("rb") as content:
                if any(private_key.search(line) for line in content):
                    yield f"{path}: contains a private key header"


def main():
    tracked = git_paths("--cached")
    new = git_paths("--others", "--exclude-standard")
    checks = {
        "Cargo dependency directions": architecture_errors(),
        "Paths, Rust and TypeScript identifiers, feature tags": vocabulary_errors(tracked + new),
        "Feature and scenario sources": specification_errors(),
        "Tracked private-file and key guard": private_file_errors(tracked),
    }
    failures = []
    for name, errors in checks.items():
        found = sorted(set(errors))
        print(f"{'FAIL' if found else 'PASS'} {name}")
        failures.extend(found)
    for failure in failures:
        print(failure, file=sys.stderr)
    return bool(failures)


if __name__ == "__main__":
    sys.exit(main())
