#!/usr/bin/env bash
set -euo pipefail

fail() {
  printf '%s\n' "$*" >&2
  exit 1
}

cd -- "$(dirname -- "${BASH_SOURCE[0]}")/.."
export SITE_ORIGIN="${SITE_ORIGIN:-https://sajenmaharjan.com.np}"
base="${DEPLOY_ROOT:-/srv/sajen-archive}"
check_origin="${DEPLOY_CHECK_ORIGIN:-http://127.0.0.1:4200}"

if ! command -v cargo >/dev/null && [[ -f "${CARGO_HOME:-$HOME/.cargo}/env" ]]; then
  source "${CARGO_HOME:-$HOME/.cargo}/env"
fi
command -v cargo >/dev/null || fail 'Install Rustup for the deployment user before running this script.'
[[ -L "$base/current" && -d "$base/current" ]] || fail "Expected an active release symlink at $base/current."

exec 9>"$base/.deploy.lock"
flock -n 9 || fail 'Another deployment is in progress.'
[[ $(git branch --show-current) == main ]] || fail 'Run this script from the main branch.'
[[ -z $(git status --porcelain) ]] || fail 'The server checkout must be clean.'

git fetch origin main
revision=$(git rev-parse FETCH_HEAD)
git merge --ff-only "$revision"
[[ $(git rev-parse HEAD) == "$revision" ]] || fail 'The local branch is ahead of origin/main.'
cargo run --release --locked -- build

previous=$(readlink -- "$base/current")
release=$(mktemp -d "$base/releases/${revision:0:7}.XXXXXX")
cp -a dist/. "$release/"
chmod -R a+rX "$release"
next="$base/current.${release##*/}"
trap 'rm -f -- "$next"' EXIT

ln -s -- "$release" "$next"
mv -Tf -- "$next" "$base/current"

if curl -fsS --max-time 15 "${check_origin%/}/" | cmp -s -- "$release/index.html" -; then
  printf 'Deployed %s at %s\nPrevious release: %s\n' "$revision" "$release" "$previous"
else
  ln -s -- "$previous" "$next"
  mv -Tf -- "$next" "$base/current"
  fail "The origin check failed. Restored $previous."
fi
