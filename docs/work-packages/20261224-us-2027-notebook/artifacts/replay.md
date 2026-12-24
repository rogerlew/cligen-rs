# Verify the integrated preview

The delivered source includes the patch. No external patch or climate
file is needed for the public build. Run from the checkout root on
Linux with the [B6 browser environment](../../20261224-us-2027-b5a-b6/artifacts/replay.md#verify-downloads-and-the-full-view)
including CHROMIUM and AXE_JS. Only the optional full check uses the
private B4 view. Keep that build on loopback.

```bash
set -eo pipefail
umask 077
export PYTHONDONTWRITEBYTECODE=1 OPENBLAS_NUM_THREADS=1
py=/workdir/wepppy/.venv/bin/python
h="$HOME/.local/share/cligen-rs"
v=$(mktemp -d)
m=docs/work-packages/20261224-us-2027-notebook
approved="$h/B6-1/verified/approved"
for name in public repeat; do
  python3 tools/pages/build.py "$v/$name"
  python3 tools/pages/check.py "$v/$name"
done
diff -qr "$v"/{public,repeat}
python3 tools/pages/build.py "$v/staged" --packages "$approved"
python3 tools/pages/check.py "$v/staged" --packages "$approved"
"$py" tools/pages/browser.py "$v/staged"
(cd "$v/staged" && sha256sum --check "$OLDPWD/$m/artifacts/staged.sha256")
(cd "$v/staged" && find . -type f -print0 | LC_ALL=C sort -z | xargs -0 sha256sum) |
  sha256sum | cmp - "$m/artifacts/tree.sha256"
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

The integrated preview on forest is
`~/.local/share/cligen-rs/B35-notebook/verified/staged/`.
Only serve this directory. The isolated B33-notebook and previous B35-1
trees are preserved. To repeat the comparison against those two previews
on forest use the same shell.

```bash
for old in "$h/B33-notebook/preview" "$h/B35-1/verified/staged"; do
  for file in 2027.b4.1.tar.gz 2027.b6.1.tar.gz catalog.json releases.json daymet.json comparison.json errors.json; do
    cmp "$v/staged/$file" "$old/$file"
  done
  diff -qr "$old/stations" "$v/staged/stations"
done
for file in daymet.js daymet.css app.js observations.html; do
  cmp "$h/B33-notebook/preview/$file" "$v/staged/$file"
done
```
