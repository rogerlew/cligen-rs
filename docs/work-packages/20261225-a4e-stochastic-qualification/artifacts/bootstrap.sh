#!/bin/bash
# Run in integration root with X pointing to fresh private study storage.
set -euo pipefail
umask 077
export PYTHONDONTWRITEBYTECODE=1 OPENBLAS_NUM_THREADS=1 OMP_NUM_THREADS=1
r=$HOME/.local/share/cligen-rs
py=/workdir/wepppy/.venv/bin/python
d=docs/work-packages/20261224-a4d-stochastic-evaluation/artifacts
b=docs/work-packages/20261224-a4b-stochastic-calibration/artifacts
mkdir -p "${X:?}"
if [[ ! -e "$X/station-cligen" ]]; then cp target/release/cligen "$X/station-cligen"; fi
echo "9dbe725b74f69000608e58f602e034673af1acd9c99e95097d27f0d79599b719  $X/station-cligen" | sha256sum -c -
(cd "$r"
sha256sum -c - <<'PINS'
f2a3ea5e7421d40dea85dcde9e2d9d89259a66126fb1236c29eaab6c12364f78  A4b-X1/SHA256SUMS
0d707972e2756f9a2070071e4b4c8daaf84dfb91c16d9ae73ec1dd66d644d225  A4c-X1/SHA256SUMS
1a6a6478c2bf055513f3ac1439e15b3a21ce3601e89536715fdc9beb35c5fee9  A4d-X1/SHA256SUMS
PINS
for s in A4{b,c,d}-X1 harder-pomeroy-20261225/tahoe; do (cd "$s" && sha256sum --quiet -c SHA256SUMS); done)
# Historical harnesses hard-code root/target and git show. Use a source export.
repo=$(git rev-parse --absolute-git-dir)
mkdir "$X/legacy"
git diff --exit-code 81544d3 -- docs/work-packages/20261224-a4[a-d]*
git ls-files -z docs/work-packages/20261224-a4[a-d]* | tar -cf - --null -T - | tar -xf - -C "$X/legacy"
git archive 81544d3 -- Cargo.toml Cargo.lock rust-toolchain.toml crates fixtures docs/work-packages/20261224-a4* docs/work-packages/20261223-a3-observed-parquet | tar -xf - -C "$X/legacy"
cd "$X/legacy"
export CARGO_TARGET_DIR=$PWD/target
bash "$b/setup.sh" /workdir/wepppy
mkdir target/a4c
cp "$r/A4c-X1/cligen" target/a4c/
export GIT_DIR=$repo GIT_WORK_TREE=$PWD
PYTHONPATH=target/study "$py" "$b/preflight.py" > target/study/synthetic.json
cmp "$b/synthetic.json" target/study/synthetic.json
cp -a "$r/A4b-X1/sample" target/study/
PYTHONPATH=target/study "$py" "$b/contract.py" > target/study/vectors.json
cmp "$b/vectors.json" target/study/vectors.json
mkdir target/a4d
cp "$r/A4d-X1"/*.{dly,meta} "$r/A4d-X1"/*-{id,ca,ut}.json target/a4d/
"$py" "$d/inputs.py"
cmp "$d/inputs.json" target/a4d/inputs.json
