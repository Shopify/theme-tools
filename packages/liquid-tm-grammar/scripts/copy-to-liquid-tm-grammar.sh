#!/usr/bin/env bash
#
# Copies the built grammar into Shopify/liquid-tm-grammar and opens a pull request there.
#
# Usage: copy-to-liquid-tm-grammar.sh [--dry-run] [<commit>]
#
# Run it from a clone of Shopify/theme-tools, after a release that changes this package's
# version is on GitHub main. <commit> is the theme-tools commit to copy (HEAD by default). The
# script copies the files that the commit holds, not the working tree.
#
# Shopify/liquid-tm-grammar holds what GitHub Linguist reads: the built grammars, their licenses,
# and a README that points to this package. It also keeps its own .github/, which closes pull
# requests from forks. The copy replaces everything else there.
#
# --dry-run copies into a fresh clone and prints the change, the commit message and the pull
# request. It commits, pushes and opens nothing.

set -euo pipefail

readonly TARGET_REPO="Shopify/liquid-tm-grammar"
readonly SOURCE_REPO="Shopify/theme-tools"
COPIED_FILES=("grammars" "LICENSE.md" "ThirdPartyNotices.txt")
KEPT_IN_TARGET=".github"
workdir=""

main() {
  local dry_run=false
  local ref="HEAD"

  while [ $# -gt 0 ]; do
    case "$1" in
      --dry-run) dry_run=true ;;
      -h | --help)
        usage
        return 0
        ;;
      -*) fail "Unknown option: $1" ;;
      *) ref="$1" ;;
    esac
    shift
  done

  require_command git
  require_command tar
  require_command node
  if [ "$dry_run" = false ]; then
    require_command gh
  fi

  local package_dir source prefix commit version
  package_dir="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
  source="$(git -C "$package_dir" rev-parse --show-toplevel)"
  prefix="$(git -C "$package_dir" rev-parse --show-prefix)"
  prefix="${prefix%/}"
  commit="$(git -C "$source" rev-parse --verify --quiet "$ref^{commit}")" ||
    fail "Not a commit: $ref"
  git -C "$source" cat-file -e "$commit:$prefix/package.json" 2>/dev/null ||
    fail "$ref has no $prefix/package.json."
  version="$(git -C "$source" show "$commit:$prefix/package.json" |
    node -e 'process.stdout.write(JSON.parse(require("fs").readFileSync(0, "utf8")).version)')"

  check_on_github_main "$commit" "$dry_run"

  local target
  workdir="$(mktemp -d)"
  trap 'rm -rf "$workdir"' EXIT
  target="$workdir/liquid-tm-grammar"

  echo "Cloning $TARGET_REPO..."
  if [ "$dry_run" = true ]; then
    git clone --quiet "https://github.com/$TARGET_REPO.git" "$target"
  else
    gh repo clone "$TARGET_REPO" "$target" -- --quiet
  fi

  check_newer_than_target "$target" "$version" "$dry_run"
  copy_grammar "$source" "$commit" "$prefix" "$target" "$version"

  if git -C "$target" diff --cached --quiet; then
    echo "$TARGET_REPO already has the grammar of $SOURCE_REPO@${commit:0:12}. Nothing to copy."
    return 0
  fi

  local branch title message body
  branch="copy-theme-tools-${commit:0:12}"
  title="Copy the grammar from $SOURCE_REPO (version $version)"
  message="$(commit_message "$title" "$commit" "$prefix")"
  body="$(pull_request_body "$commit" "$prefix" "$version")"

  if [ "$dry_run" = true ]; then
    print_dry_run "$target" "$branch" "$message" "$title" "$body"
    return 0
  fi

  git -C "$target" switch --quiet -c "$branch"
  git -C "$target" commit --quiet -F - <<<"$message"
  git -C "$target" push --quiet -u origin "$branch"
  (cd "$target" && gh pr create --repo "$TARGET_REPO" --base main --head "$branch" --title "$title" --body "$body")
}

usage() {
  sed -n '3,14s/^# \{0,1\}//p' "${BASH_SOURCE[0]}"
}

# Replaces the target's files with the built grammar at the commit and a README, and stages them.
copy_grammar() {
  local source="$1" commit="$2" prefix="$3" target="$4" version="$5"

  git -C "$target" rm -r --quiet --ignore-unmatch -- . ":(exclude)$KEPT_IN_TARGET"
  git -C "$source" archive --format=tar "$commit:$prefix" -- "${COPIED_FILES[@]}" | tar -x -C "$target"
  readme "$prefix" "$version" >"$target/README.md"
  git -C "$target" add -A
}

readme() {
  local prefix="$1" version="$2"
  cat <<EOF
# Shopify Liquid TextMate grammar

This repository holds the built TextMate grammar that [GitHub Linguist](https://github.com/github-linguist/linguist) uses to highlight Liquid.

Its source is [\`$prefix\`](https://github.com/$SOURCE_REPO/tree/main/$prefix) in [$SOURCE_REPO](https://github.com/$SOURCE_REPO). Report bugs and ask for changes in the [$SOURCE_REPO issues](https://github.com/$SOURCE_REPO/issues).

| File | Scope |
| --- | --- |
| \`grammars/liquid.tmLanguage.json\` | \`text.html.liquid\` |
| \`grammars/liquid-injection.tmLanguage.json\` | \`liquid.injection\` |

These files are version $version of the grammar.
EOF
}

# A copy never moves Shopify/liquid-tm-grammar back to an older version. A dry run only warns.
check_newer_than_target() {
  local target="$1" version="$2" dry_run="$3"
  local copied
  copied="$(sed -n 's/^These files are version \(.*\) of the grammar\.$/\1/p' "$target/README.md" 2>/dev/null)"
  [ -n "$copied" ] || return 0

  if node -e '
    const [a, b] = process.argv.slice(1).map((v) => v.split("-")[0].split(".").map(Number));
    const order = a.map((n, i) => n - b[i]).find((d) => d !== 0) ?? 0;
    process.exit(order < 0 ? 1 : 0);
  ' "$version" "$copied"; then
    return 0
  fi

  if [ "$dry_run" = true ]; then
    echo "Warning: $TARGET_REPO has version $copied, newer than $version. A real run stops here." >&2
    return 0
  fi
  fail "$TARGET_REPO has version $copied, newer than $version. Copy from an up-to-date main."
}

# A release is on GitHub when its commit is on main. A dry run only warns.
check_on_github_main() {
  local commit="$1" dry_run="$2"
  local status=""

  if command -v gh >/dev/null 2>&1; then
    status="$(gh api "repos/$SOURCE_REPO/compare/main...$commit" --jq .status 2>/dev/null || true)"
  fi

  case "$status" in
    behind | identical) return 0 ;;
  esac

  if [ "$dry_run" = true ]; then
    echo "Warning: $commit is not on $SOURCE_REPO main. A real run stops here." >&2
    return 0
  fi
  fail "$commit is not on $SOURCE_REPO main. Copy a release after it reaches GitHub."
}

commit_message() {
  local title="$1" commit="$2" prefix="$3"
  cat <<EOF
$title

Copied from $prefix at
https://github.com/$SOURCE_REPO/tree/$commit/$prefix
EOF
}

pull_request_body() {
  local commit="$1" prefix="$2" version="$3"
  cat <<EOF
This pull request copies the Liquid grammar, version $version, from [\`$prefix\` in $SOURCE_REPO](https://github.com/$SOURCE_REPO/tree/$commit/$prefix) at $SOURCE_REPO@${commit:0:12}.

The grammar's source is \`$prefix\` in $SOURCE_REPO. This repository keeps the built grammar for GitHub Linguist.
EOF
}

print_dry_run() {
  local target="$1" branch="$2" message="$3" title="$4" body="$5"

  echo
  echo "Dry run: these files would change in $TARGET_REPO:"
  git -C "$target" diff --cached --name-status
  echo
  git -C "$target" diff --cached --stat | tail -n 1
  echo
  echo "Commit on branch $branch:"
  indent "$message"
  echo
  echo "Pull request on $TARGET_REPO, base main: $title"
  indent "$body"
}

indent() {
  local line
  while IFS= read -r line; do
    printf '  %s\n' "$line"
  done <<<"$1"
}

require_command() {
  command -v "$1" >/dev/null 2>&1 || fail "This script needs $1."
}

fail() {
  echo "Error: $*" >&2
  exit 1
}

main "$@"
