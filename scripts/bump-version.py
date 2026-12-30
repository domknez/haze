#!/usr/bin/env python3
"""Prepare a release: set the version and move the changelog's Unreleased notes under it.

    scripts/bump-version.py 0.4.0 ["Entry used if Unreleased is empty"]
    scripts/bump-version.py minor|patch|major [...]

Updates Cargo.toml, Cargo.lock, CHANGELOG.md (Unreleased -> new version, a fresh empty
Unreleased on top), drops the "*(next release)*" markers from the README and the guide,
and refreshes the README's contributor photos from GitHub. Prints the new version. Commit
and tag (v<version>) afterwards; the tag triggers the Release workflow.
"""

import datetime
import json
import pathlib
import re
import sys
import urllib.request

ROOT = pathlib.Path(__file__).resolve().parent.parent
REPO = "domknez/haze"
MAINTAINER = "domknez"


def current_version() -> str:
    return re.search(r'^version = "(.+?)"', (ROOT / "Cargo.toml").read_text(), re.M).group(1)


def next_version(arg: str) -> str:
    if re.fullmatch(r"\d+\.\d+\.\d+", arg):
        return arg
    major, minor, patch = map(int, current_version().split("."))
    return {
        "major": f"{major + 1}.0.0",
        "minor": f"{major}.{minor + 1}.0",
        "patch": f"{major}.{minor}.{patch + 1}",
    }[arg]


def set_version(version: str) -> None:
    toml = ROOT / "Cargo.toml"
    toml.write_text(re.sub(r'^version = ".+?"', f'version = "{version}"', toml.read_text(), count=1, flags=re.M))
    lock = ROOT / "Cargo.lock"
    lock.write_text(re.sub(r'(name = "haze"\nversion = )".+?"', rf'\1"{version}"', lock.read_text(), count=1))


def update_changelog(version: str, fallback_entry: str | None) -> None:
    path = ROOT / "CHANGELOG.md"
    text = path.read_text()
    head, rest = text.split("## Unreleased\n", 1)
    # Unreleased notes run until the next version heading.
    match = re.search(r"^## ", rest, re.M)
    notes, older = (rest[: match.start()], rest[match.start() :]) if match else (rest, "")
    notes = notes.strip()
    if not notes and fallback_entry:
        notes = f"- {fallback_entry}"
    today = datetime.date.today().isoformat()
    section = f"## {version} ({today})\n\n{notes}\n\n" if notes else f"## {version} ({today})\n\n"
    path.write_text(f"{head}## Unreleased\n\n{section}{older}")


def drop_next_release_markers() -> None:
    for name in ("README.md", "docs/guide.md"):
        path = ROOT / name
        path.write_text(path.read_text().replace(" *(next release)*", ""))


def update_contributors() -> None:
    """Rewrite the photos between the README's contributors comments, most commits first."""
    try:
        # shortcut: the first 100 contributors, follow the pages when there are more
        url = f"https://api.github.com/repos/{REPO}/contributors?per_page=100"
        with urllib.request.urlopen(url, timeout=15) as response:
            people = json.load(response)
        logins = [p["login"] for p in people if p["type"] == "User" and p["login"] != MAINTAINER]
    except (OSError, ValueError, KeyError, TypeError) as error:
        # Never hold up a release for this. stdout is the version, so warn on stderr.
        print(f"contributors not refreshed: {error}", file=sys.stderr)
        return
    photos = "".join(
        f'<a href="https://github.com/{login}"><img src="https://images.weserv.nl/'
        f"?url=avatars.githubusercontent.com/{login}&w=192&h=192&fit=cover&mask=circle&output=png"
        f'" width="64" alt="{login}" title="{login}"></a>\n'
        for login in logins
    )
    if photos:
        photos += "<br>\n"
    path = ROOT / "README.md"
    path.write_text(
        re.sub(
            r"(<!-- contributors:start.*?-->\n).*?(<!-- contributors:end -->)",
            lambda m: m[1] + photos + m[2],
            path.read_text(),
            flags=re.S,
        )
    )


def main() -> None:
    if len(sys.argv) < 2:
        sys.exit(__doc__)
    version = next_version(sys.argv[1])
    set_version(version)
    update_changelog(version, sys.argv[2] if len(sys.argv) > 2 else None)
    drop_next_release_markers()
    update_contributors()
    print(version)


if __name__ == "__main__":
    main()
