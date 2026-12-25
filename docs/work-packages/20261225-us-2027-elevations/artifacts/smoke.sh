#!/usr/bin/env bash
# Exercise each reviewed station with the pinned B5 faithful-mode binary.
set -euo pipefail
umask 077
bin="$PWD/target/release/cligen"
printf '%s  %s\n' 9dbe725b74f69000608e58f602e034673af1acd9c99e95097d27f0d79599b719 "$bin" | sha256sum -c --quiet
stage=$(realpath "$1")
records=$(realpath "$(dirname "$0")/changes.csv")
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
cd "$work"
cat > run.yaml <<'YAML'
cligen_runspec: 1
station: {par: input.par}
mode: continuous
simulation: {begin_year: 1, years: 10, interpolation: none}
rng: {burn: 0}
generation_profile: faithful_5_32_3
qc_filter: faithful
output: {cli: run.cli, quality: true}
YAML
tail -n +2 "$records" | cut -d, -f1 | while read -r key; do
    cp "$stage/2027.b6.5/$key" input.par
    "$bin" run run.yaml >/dev/null
    awk 'NF == 13 && $1 ~ /^[0-9]+$/ {days++} END {exit days != 3652}' run.cli
    printf '%s  %s\n' "$(sha256sum run.cli | cut -d' ' -f1)" "$key"
    rm run.cli run.cli.quality.json
done
