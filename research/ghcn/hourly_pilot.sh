#!/bin/sh
set -eu
# Run from the cligen-rs repository root after building the hourly fixture.
: "${WEPPCLIFF:?Set WEPPCLIFF to the pinned WEPPCLIFF-Python checkout}"
out="${1:?Supply a fresh output directory}"
shift
if [ "$#" -gt 1 ] || { [ "$#" -eq 1 ] && [ "$1" != --prism ]; }; then
    echo "Usage: $0 OUT [--prism]" >&2
    exit 2
fi
source_tag=ghcnh-hourly-masked
if [ "${1:-}" = --prism ]; then
    source_tag=ghcnh-hourly-prism-masked
fi
python -m research.ghcn.hourly_model --out "$out" "$@"
cp fixtures/new-meadows-id/id106388.par "$out/station.par"
sed "s/ghcnd-masked/$source_tag/" research/ghcn/spokane.yaml > "$out/spokane.yaml"
cargo run -q --bin cligen -- run "$out/spokane.yaml"
"$WEPPCLIFF/.venv/bin/python" research/ghcn/weppcliff.py "$WEPPCLIFF" "$out"
python -m research.ghcn.hourly_score --out "$out"
