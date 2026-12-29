#!/bin/bash
# Repeat the frozen evaluation in a new run directory from repository root.
source research/ghcn-rs/intensity/i6/env.sh
run=${1:-"$pkg/raw/replay-$(date -u +%Y%m%dT%H%M%S)-$$"}
shasum -a 256 -c "$art/freeze.sha256"
bash "$scripts/predict.sh" "$run"
bash "$scripts/score.sh" "$run"
for receipt in decisions.csv intervals.csv metrics.csv resolution.csv states.csv scores.sha256;do
  cmp "$art/$receipt" "$run/parallel/$receipt"
done
echo "I6 receipts reproduced in $run"
