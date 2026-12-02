#!/usr/bin/env bash
# The ffmpeg the build links (the system's, Homebrew's or the one downloaded on
# Windows), as FFMPEG_VERSION: the build cache goes with it, since ffmpeg's bindings
# remember where its libraries were.
set -euo pipefail
version=$(pkg-config --modversion libavutil 2>/dev/null || basename "${FFMPEG_DIR:-unknown}")
echo "ffmpeg: $version"
echo "FFMPEG_VERSION=$version" >> "$GITHUB_ENV"
