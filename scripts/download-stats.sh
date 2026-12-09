#!/usr/bin/env bash
# Downloads of each release, from GitHub's own counts (haze itself reports nothing).
#
#   scripts/download-stats.sh [owner/repo]
#
# "updates" counts SHA256SUMS.txt.sig: the in-app updater fetches it once for every
# update it installs, and people downloading by hand rarely do, so it stands for the
# copies that updated themselves to that release. Visitor counts for the last 14 days
# follow when your gh login can see the repository's traffic (push access).
set -euo pipefail

repo=${1:-domknez/haze}

gh api --paginate "repos/$repo/releases?per_page=100" --jq '
  .[] | [
    .tag_name,
    .published_at,
    ([.assets[] | select(.name | test("\\.dmg$")) | .download_count] | add // 0),
    ([.assets[] | select(.name | test("windows.*\\.zip$")) | .download_count] | add // 0),
    ([.assets[] | select(.name | test("linux-(x86_64|aarch64)(\\.tar\\.gz)?$")) | .download_count] | add // 0),
    ([.assets[] | select(.name == "SHA256SUMS.txt.sig") | .download_count] | add // 0)
  ] | @tsv' |
  sort -t$'\t' -k2,2 |
  awk -F'\t' '
    BEGIN { printf "%-9s %-10s %6s %8s %6s %7s %8s\n", "release", "published", "macOS", "Windows", "Linux", "total", "updates" }
    {
      total = $3 + $4 + $5
      printf "%-9s %-10s %6d %8d %6d %7d %8d\n", $1, substr($2, 1, 10), $3, $4, $5, total, $6
      mac += $3; win += $4; lin += $5; all += total; upd += $6
    }
    END { printf "%-20s %6d %8d %6d %7d %8d\n", "all releases", mac, win, lin, all, upd }'

if views=$(gh api "repos/$repo/traffic/views" --jq '"\(.count) views by \(.uniques) visitors"' 2>/dev/null); then
  echo
  echo "last 14 days: $views"
  gh api "repos/$repo/traffic/popular/referrers" --jq '.[] | "  from \(.referrer): \(.uniques) visitors"'
fi
