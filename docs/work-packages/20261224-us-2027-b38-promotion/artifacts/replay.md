# Rebuild or replay 2027.b6.2

## Replay a station

The project tool now knows B3.1 (2027.b4.1), B3.2 (2027.b6.1) and
B3.8 (2027.b6.2). Use the checkout containing this file and the exact
[B5 release binary](../../20261224-us-2027-b5/artifacts/build.json)
at target/release/cligen. Verify an archive against its [receipt](releases.json).
Each extracted version directory contains the files directly.

```bash
set -eo pipefail
umask 077
work=$(mktemp -d)
v=2027.b6.2
archive=$PWD/$v.tar.gz
echo "7c7258db6bb5c85463ca360caa194e155fd5a710e7e4998999a6bbb8c7d57e88  $archive" | sha256sum --check -
mkdir "$work/$v"
tar -xzf "$archive" -C "$work/$v"
tool=tools/us2027_b6/project.py
pin=$(python3 "$tool" create "$work" "$work/project" "$v" id106388.par --years 30 --burn 0)
python3 "$tool" replay "$work/project" "$pin"
```

Keep the pin separately from the project and retain the archive.
The collection is provisional. Explicit selection does not replace a
generator default or rewrite an existing project.

## Scientific rebuild on forest

From the repository root use the [B6 environment](../../20261224-us-2027-b5a-b6/artifacts/replay.md)
with the [B3.8 fit summaries](../../20261224-us-2027-b38/artifacts/replay.md)
and read-only B12-1 grid snapshot. Assertions must be enabled.
The application uses Snapshot(False) and verifies all 10,920 catalog
reads. Never acquire or reopen any reserved point data. Private output
must stay under the user data directory. Allow for two complete builds.

```bash
set -eo pipefail
umask 077
export PYTHONDONTWRITEBYTECODE=1 OPENBLAS_NUM_THREADS=1
py=/workdir/wepppy/.venv/bin/python
h="$HOME/.local/share/cligen-rs"
w=$(mktemp -d "$h/B38-build.XXXXXXXX")
a=docs/work-packages/20261224-us-2027-b38-promotion/artifacts
b=docs/work-packages/20261224-us-2027-b3a-b3b/artifacts
old=docs/work-packages/20261224-us-2027-b5a-b6/artifacts
t=tools/us2027_b38
"$py" "$b/preflight.py" | cmp - "$old/preflight.json"
"$py" "$t/test_promote.py"
for n in 1 2; do
  "$py" "$t/promote.py" "$w/science$n"
  cmp "$w/science$n/science.json" "$a/science.json"
  "$py" "$t/export.py" release "$w/science$n" "$w/export$n"
  cmp "$w/export$n/releases.json" "$a/releases.json"
done
diff -qr "$w"/science{1,2}
diff -qr "$w"/export{1,2}
"$py" "$t/export.py" compare "$w/science1" "$w/grades"
for file in revision.csv comparison.json; do cmp "$w/grades/$file" "$a/$file"; done
mkdir "$w/stage"
cp -r "$h/B6-1/final-packages"/2027.* "$w/stage/"
cp -r "$w/export1"/2027.* "$w/stage/"
B6_PACKAGES="$w/stage" "$py" -m unittest discover -s tools/us2027_b6 | cmp - "$old/project.json"
"$py" "$t/replay.py" "$w/stage" "$w/projects" | cmp - "$a/project.json"
"$py" "$t/normals.py" "$w/stage" "$w/regional"
for file in normals.json station_normals.json; do cmp "$w/regional/$file" "$a/$file"; done
```

## Notebook

For the original site checksums use the promotion checkout at 6507cce.
The [station summary update](../../20261224-us-2027-b38-summary/package.md)
has separate preview hashes and uses the same immutable releases.

Use the [B6 browser environment](../../20261224-us-2027-b5a-b6/artifacts/replay.md#verify-downloads-and-the-full-view)
including CHROMIUM and AXE_JS. The public build requires only Python
and the repository. The staged build also needs all three bundles.

```bash
for name in public repeat; do
  python3 tools/pages/build.py "$w/$name"
  python3 tools/pages/check.py "$w/$name"
done
diff -qr "$w"/{public,repeat}
python3 tools/pages/build.py "$w/staged" --packages "$w/stage"
python3 tools/pages/check.py "$w/staged" --packages "$w/stage"
"$py" tools/pages/browser.py "$w/staged"
(cd "$w/staged" && sha256sum --check "$OLDPWD/$a/staged.sha256")
(cd "$w/staged" && find . -type f -print0 | LC_ALL=C sort -z | xargs -0 sha256sum) |
  sha256sum | cmp - "$a/staged-tree.sha256"
args=(--packages "$w/stage" --local "$h/B4-1/archive")
"$py" tools/pages/build.py "$w/full" "${args[@]}"
"$py" tools/pages/check.py "$w/full" "${args[@]}"
"$py" tools/pages/browser.py "$w/full" --full
python3 -m unittest discover -s tools/pages
uvx ruff check tools/pages tools/us2027_b6 "$t"
uvx ruff format --check tools/pages tools/us2027_b6 "$t"
actionlint .github/workflows/pages.yml
cargo fmt --check
cargo clippy --all-targets -- -D warnings
cargo test
```

The preserved preview on forest is
`~/.local/share/cligen-rs/B38-promotion/verified/staged/`.
Serve only that directory. Keep the private B4 chart test on loopback.
Hosted publication still requires reviewed integration and approved
bundles mounted read-only on the isolated runner. No topic deployment.
