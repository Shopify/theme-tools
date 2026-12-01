#!/usr/bin/env bash
#
# Copies this package into Shopify/liquid-tm-grammar and opens a pull request there.
#
# Usage: copy-to-liquid-tm-grammar.sh [--dry-run] [<commit>]
#
# Run it from a clone of Shopify/theme-tools, after a release that changes this package's
# version is on GitHub main. <commit> is the theme-tools commit to copy (HEAD by default). The
# script copies the files that the commit holds, not the working tree.
#
# Shopify/liquid-tm-grammar keeps its own .github/ and yarn.lock. The copy leaves this script out.
#
# --dry-run copies into a fresh clone and prints the change, the commit message and the pull
# request. It commits, pushes and opens nothing.

set -euo pipefail

readonly TARGET_REPO="Shopify/liquid-tm-grammar"
readonly SOURCE_REPO="Shopify/theme-tools"
KEPT_IN_TARGET=(".github" "yarn.lock")
LEFT_OUT_OF_COPY=("scripts/copy-to-liquid-tm-grammar.sh")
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

  copy_package "$source" "$commit" "$prefix" "$target"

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

# Replaces the target's files with the package's files at the commit, and stages the result.
copy_package() {
  local source="$1" commit="$2" prefix="$3" target="$4"
  local path
  local excludes=()

  for path in "${KEPT_IN_TARGET[@]}"; do
    excludes+=(":(exclude)$path")
  done
  git -C "$target" rm -r --quiet -- . "${excludes[@]}"
  git -C "$source" archive --format=tar "$commit:$prefix" | tar -x -C "$target"

  for path in "${LEFT_OUT_OF_COPY[@]}"; do
    rm -f "$target/$path"
    rmdir "$(dirname "$target/$path")" 2>/dev/null || true
  done

  for path in "${KEPT_IN_TARGET[@]}"; do
    rm -rf "${target:?}/$path"
    if git -C "$target" cat-file -e "HEAD:$path" 2>/dev/null; then
      git -C "$target" checkout --quiet HEAD -- "$path"
    fi
  done

  git -C "$target" add -A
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

The grammar's source is \`$prefix\` in $SOURCE_REPO. This repository keeps a copy of it.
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
