# Reproduce B3.8

Use the [B3.5 environment](../../20261224-us-2027-b35/artifacts/replay.md)
on Linux with assertions enabled. From the checkout root run the following.
The preflight and fixtures require no private data.

```bash
set -eo pipefail
export PYTHONDONTWRITEBYTECODE=1 OPENBLAS_NUM_THREADS=1
py=/workdir/wepppy/.venv/bin/python
b=docs/work-packages/20261224-us-2027-b3a-b3b/artifacts
d=docs/work-packages/20261224-us-2027-b33/artifacts
e=docs/work-packages/20261224-us-2027-b34/artifacts
k=docs/work-packages/20261224-us-2027-b35/artifacts
r=docs/work-packages/20261224-us-2027-b36/artifacts
u=docs/work-packages/20261224-us-2027-b37/artifacts
a38=docs/work-packages/20261224-us-2027-b38/artifacts
"$py" "$b/preflight.py" | cmp - "$a38/preflight.json"
"$py" "$d/test_constraint.py"
"$py" "$e/test_persistence.py"
"$py" "$k/test_continuation.py"
"$py" "$r/test_monthly.py"
"$py" "$u/test_frequency.py"
"$py" "$a38/test_joint.py"
uvx ruff check "$a38"
uvx ruff format --check "$a38"
```

The comparison requires only the two [digest-pinned fit summaries](../../20261224-us-2027-b34/artifacts/design.md).
Never rebuild or substitute a daily snapshot. The first script fits
the frozen two-parameter correction and checks the reference scores.
The second uses SciPy 1.13.1 to solve the two equations simultaneously,
verify every training moment and out-of-block prediction, and describe
the difference from B3.6. It reads no reserved observations.

```bash
"$py" "$a38/joint.py" | cmp - "$a38/joint.json"
"$py" "$a38/check_joint.py" | cmp - "$a38/contrast.json"
```

## Site and gates

Use the [B6 browser environment](../../20261224-us-2027-b5a-b6/artifacts/replay.md#verify-downloads-and-the-full-view)
including CHROMIUM and AXE_JS. The staged site uses only the approved
archives. Keep the full test on loopback because it adds private B4 charts.

```bash
umask 077
h="$HOME/.local/share/cligen-rs"
v=$(mktemp -d)
approved="$h/B6-1/verified/approved"
for name in public repeat; do
  python3 tools/pages/build.py "$v/$name"
  python3 tools/pages/check.py "$v/$name"
done
diff -qr "$v"/{public,repeat}
python3 tools/pages/build.py "$v/staged" --packages "$approved"
python3 tools/pages/check.py "$v/staged" --packages "$approved"
"$py" tools/pages/browser.py "$v/staged"
diff -qr "$h/B37-1/verified/staged/stations" "$v/staged/stations"
for file in 2027.b4.1.tar.gz 2027.b6.1.tar.gz catalog.json releases.json app.js comparison.json errors.json daymet.json monthly.json by_month.json frequency.json onset.json; do
  cmp "$v/staged/$file" "$h/B37-1/verified/staged/$file"
done
for file in joint.json contrast.json; do
  cmp "$v/staged/$file" "$a38/$file"
done
(cd "$v/staged" && sha256sum --check "$OLDPWD/$a38/staged.sha256")
(cd "$v/staged" && find . -type f -print0 | LC_ALL=C sort -z | xargs -0 sha256sum) |
  sha256sum | cmp - "$a38/staged-tree.sha256"
args=(--packages "$approved" --local "$h/B4-1/archive")
"$py" tools/pages/build.py "$v/full" "${args[@]}"
"$py" tools/pages/check.py "$v/full" "${args[@]}"
"$py" tools/pages/browser.py "$v/full" --full
uvx ruff check tools/pages
uvx ruff format --check tools/pages
cargo fmt --check
cargo clippy --all-targets -- -D warnings
cargo test
```

The staged preview on forest is
`~/.local/share/cligen-rs/B38-1/verified/staged/`.
Serve only this directory. Open joint.html and decisions.html#d15
through the local HTTP server.
