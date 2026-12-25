#!/usr/bin/env bash
#
# Starts a Vyrds game server on this machine for the example app and its
# integration test, and prints the two --dart-define values that point the
# app at it.
#
# The server is the repository's own vyrds-server. It gets a temporary
# folder, a certificate made for this run, the classic ruleset, the shipped
# word list and any free loopback port. It runs until this script is stopped
# with Ctrl-C or a termination signal; the folder is removed then.

set -euo pipefail

repo="$(cd "$(dirname "${BASH_SOURCE[0]}")/../../../.." && pwd -P)"
ruleset="$repo/data/classic.json"
words="$repo/data/words/vyrds-words-1.vwl"

work="$(mktemp -d "${TMPDIR:-/tmp}/vyrds-local-server.XXXXXX")"
server_pid=""

stop() {
  trap - EXIT INT TERM
  if [[ -n "$server_pid" ]] && kill -0 "$server_pid" 2>/dev/null; then
    kill "$server_pid" 2>/dev/null || true
    wait "$server_pid" 2>/dev/null || true
  fi
  rm -rf "$work"
}
trap stop EXIT
trap 'exit 130' INT
trap 'exit 143' TERM

cd "$repo"
cargo build --locked --quiet -p vyrds-server
cargo run --locked --quiet -p vyrds-server -- dev-cert --out "$work/tls" >/dev/null

cat >"$work/server.toml" <<TOML
listen = "127.0.0.1:0"
data_dir = "data"
ruleset = '$ruleset'
word_lists = ['$words']
max_games = 100

[tls]
certificate = "tls/cert.pem"
private_key = "tls/key.pem"
TOML

cargo run --locked --quiet -p vyrds-server -- serve --config "$work/server.toml" \
  >"$work/server.out" &
server_pid=$!

address=""
for _ in $(seq 1 300); do
  if ! kill -0 "$server_pid" 2>/dev/null; then
    echo "the server stopped before it listened" >&2
    exit 1
  fi
  address="$(sed -n 's/^listening on //p' "$work/server.out" | head -n 1)"
  [[ -n "$address" ]] && break
  sleep 0.2
done
if [[ -z "$address" ]]; then
  echo "the server did not say where it listens" >&2
  exit 1
fi

certificate="$(base64 <"$work/tls/cert.pem" | tr -d '\n')"

echo "address:     $address"
echo "certificate: $work/tls/cert.pem"
echo "server pid:  $server_pid"
echo
echo "Pass these to flutter run or flutter test, then stop this script with Ctrl-C:"
echo
echo "--dart-define=VYRDS_ADDRESS=$address --dart-define=VYRDS_CERT_B64=$certificate"

wait "$server_pid"
