# Reproduce B3.3

Use the cligen-rs checkout on Linux with the [B6 Python environment](../../20261224-us-2027-b5a-b6/artifacts/replay.md)
and assertions enabled. The public fixture test needs no private data.
The scientific comparison requires only the B6-1/science/fit.parquet
object in the original operator data directory. It checks the [pinned
digest](design.md) before decoding and uses the existing fit partitions.
Never rebuild the snapshot, scan the data root or substitute daily files.

From the checkout root run the following with CPython 3.12, pandas 2.2.2,
NumPy 1.26.0 and PyArrow 16.1.0. All outputs below are aggregate only.

```bash
set -eo pipefail
export PYTHONDONTWRITEBYTECODE=1 OPENBLAS_NUM_THREADS=1
d=docs/work-packages/20261224-us-2027-b33/artifacts
b=docs/work-packages/20261224-us-2027-b3a-b3b/artifacts
py=/workdir/wepppy/.venv/bin/python
"$py" "$b/preflight.py" | cmp - "$d/preflight.json"
"$py" "$d/test_constraint.py"
"$py" "$d/constraint.py" | cmp - "$d/balance.json"
"$py" "$d/diagnose.py" | cmp - "$d/diagnosis.json"
uvx ruff check "$d"
uvx ruff format --check "$d"
```

The two reports have different purposes. The first reproduces the frozen
decisions. The second explains the sign and size of the mean errors
after scoring. Its 10% frequency split never changes an estimate or gate.
The separate numerical fixture iterates one day at a time and checks the
closed-form calendar propagation on stationary and seasonal examples.

## Notebook and release identity

Run from the same checkout with the B6 [browser setup](../../20261224-us-2027-b5a-b6/artifacts/replay.md#verify-downloads-and-the-full-view).
Only the approved B6 downloads are needed for staged. The optional full
test also uses the previously verified private B4 charts. Serve only
staged for public preview. Keep the full test on loopback.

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
(cd "$v/staged" && sha256sum --check "$OLDPWD/$d/staged.sha256")
(cd "$v/staged" && find . -type f -print0 | LC_ALL=C sort -z | xargs -0 sha256sum) |
  sha256sum | cmp - "$d/staged-tree.sha256"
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

The retained preview is `~/.local/share/cligen-rs/B33-1/verified/staged/`
on forest. Open `balance.html` and `decisions.html#d09` under a local HTTP
server. The B6 preview remains as originally built.
