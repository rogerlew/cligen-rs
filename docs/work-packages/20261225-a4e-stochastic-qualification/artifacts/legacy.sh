#!/bin/bash
# Continue the archived replay after the input check in bootstrap.sh.
set -euo pipefail
umask 077
export GIT_DIR=$(git rev-parse --absolute-git-dir)
export GIT_WORK_TREE=$X/legacy
export PYTHONDONTWRITEBYTECODE=1 OPENBLAS_NUM_THREADS=1 OMP_NUM_THREADS=1
cd "$GIT_WORK_TREE"
d=docs/work-packages/20261224-a4d-stochastic-evaluation/artifacts
t=target/a4d
py=/workdir/wepppy/.venv/bin/python
cmp "$d/inputs.json" "$t/inputs.json"
test ! -e "$t/first"
source <(sed -n '/matrix.py/,$p' "$d/replay.sh")
