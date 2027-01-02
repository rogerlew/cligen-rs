#!/bin/bash
# From the repository root. Optional new output, I3 run and I4 run.
set -euo pipefail
exec bash research/ghcn-rs/intensity/i4/replay.sh --retrospective "$@"
