# Reproduce B3.5

Use the [B3 environment](../../20261224-us-2027-b3a-b3b/artifacts/replay.md)
with assertions enabled on Linux. Run from the repository root using
CPython 3.12, NumPy 1.26.0, pandas 2.2.2 and PyArrow 16.1.0.
Preflight and fixtures use no private data.

```bash
set -eo pipefail
export PYTHONDONTWRITEBYTECODE=1 OPENBLAS_NUM_THREADS=1
py=/workdir/wepppy/.venv/bin/python
b=docs/work-packages/20261224-us-2027-b3a-b3b/artifacts
d=docs/work-packages/20261224-us-2027-b33/artifacts
e=docs/work-packages/20261224-us-2027-b34/artifacts
k=docs/work-packages/20261224-us-2027-b35/artifacts
"$py" "$b/preflight.py" | cmp - "$k/preflight.json"
"$py" "$d/test_constraint.py"
"$py" "$e/test_persistence.py"
"$py" "$k/test_continuation.py"
uvx ruff check "$k"
uvx ruff format --check "$k"
```

The numerical portion requires only the [pinned development summaries](../../20261224-us-2027-b34/artifacts/design.md).
Do not rebuild the snapshot or substitute daily records. Keep the original
numerical environment for byte identity. The first comparison reproduces
all frozen decisions. The second checks them by separate arithmetic and
records the exploratory count of subsets reaching the gain threshold.

```bash
"$py" "$k/continuation.py" | cmp - "$k/continuation.json"
"$py" "$k/verify.py" | cmp - "$k/sensitivity.json"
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
diff -qr "$h/B6-1/verified/staged/stations" "$v/staged/stations"
for file in 2027.b4.1.tar.gz 2027.b6.1.tar.gz catalog.json releases.json app.js comparison.json errors.json; do
  cmp "$v/staged/$file" "$h/B6-1/verified/staged/$file"
done
for file in continuation.json sensitivity.json; do cmp "$v/staged/$file" "$k/$file"; done
(cd "$v/staged" && sha256sum --check "$OLDPWD/$k/staged.sha256")
(cd "$v/staged" && find . -type f -print0 | LC_ALL=C sort -z | xargs -0 sha256sum) |
  sha256sum | cmp - "$k/staged-tree.sha256"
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

The retained preview on forest is
`~/.local/share/cligen-rs/B35-1/verified/staged/`.
Serve only that directory for public preview. Open continuation.html and
decisions.html#d11 through the local HTTP server. B6, B3.3 and B3.4 previews
remain intact.
