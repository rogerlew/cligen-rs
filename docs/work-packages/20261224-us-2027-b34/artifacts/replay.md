# B3.4 replay

Use the [B3 environment](../../20261224-us-2027-b3a-b3b/artifacts/replay.md)
on Linux with assertions enabled, NumPy 1.26.0, pandas 2.2.2 and PyArrow
16.1.0. From the checkout root run the following. The preflight and
synthetic fixtures use no private data.

```bash
set -eo pipefail
export PYTHONDONTWRITEBYTECODE=1 OPENBLAS_NUM_THREADS=1
py=/workdir/wepppy/.venv/bin/python
b=docs/work-packages/20261224-us-2027-b3a-b3b/artifacts
e=docs/work-packages/20261224-us-2027-b34/artifacts
"$py" "$b/preflight.py" | cmp - "$e/preflight.json"
"$py" "$e/test_persistence.py"
uvx ruff check "$e"
uvx ruff format --check "$e"
```

Numerical replay reads the two digest-pinned [fit files](design.md)
under the operator data directory. Never substitute other files or
rebuild a snapshot. Output contains aggregate probabilities only.

```bash
"$py" "$e/persistence.py" | cmp - "$e/persistence.json"
```

Use the original numerical environment for byte-level comparison.
Other linear algebra libraries may differ in the last digits. The
fixtures independently compare against direct integer counts for
5,000 synthetic cases and check tied and inconsistent probabilities.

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
cmp "$v/staged/persistence.json" "$e/persistence.json"
(cd "$v/staged" && sha256sum --check "$OLDPWD/$e/staged.sha256")
(cd "$v/staged" && find . -type f -print0 | LC_ALL=C sort -z | xargs -0 sha256sum) |
  sha256sum | cmp - "$e/staged-tree.sha256"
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
`~/.local/share/cligen-rs/B34-1/verified/staged/`.
Serve only that directory for public preview. Open persistence.html and
decisions.html#d10 through the local HTTP server. B6 and B3.3 previews
remain intact.
