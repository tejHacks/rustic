#!/bin/sh
# Builds the React app and starts Rustic at http://localhost:4500
set -e
cd "$(dirname "$0")"
[ -d web/node_modules ] || npm --prefix web install
npm --prefix web run build
exec cargo run --release -p rustic
