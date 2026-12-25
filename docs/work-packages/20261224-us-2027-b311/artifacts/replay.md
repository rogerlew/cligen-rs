# Reproduce the B3.11 explorer

Use the [station chart environment](../../20261224-us-2027-station-charts/artifacts/replay.md)
from the repository root. Use the pinned original comparisons.json,
B310-1 archives, unpacked stages and the prior verified seasonal site.
No acquisition or observed station series are required. Keep the work
tree outside Git and do not serve it. Set CHROMIUM and AXE_JS as in
the earlier replay.

```bash
set -eo pipefail
umask 077
export OPENBLAS_NUM_THREADS=1 PYTHONDONTWRITEBYTECODE=1
h=$HOME/.local/share/cligen-rs
py=/workdir/wepppy/.venv/bin/python
u=$h/B310-1
t=tools/us2027_b310
d=docs/work-packages/20261224-us-2027-b3a-b3b/artifacts
p=docs/work-packages/20261224-us-2027-b310/artifacts
e=docs/work-packages/20261224-us-2027-b311/artifacts
r=$(mktemp -d "$h/B311.XXXXXXXX")
"$py" "$d/preflight.py" | cmp - "$d/preflight.json"
"$py" "$t/calendar_window.py" | cmp - "$p/preflight.json"
"$py" -m unittest discover -s "$t"
for dir in one two; do
    "$py" "$t/support.py" "$r/$dir" "$h/B310-charts/derived/comparisons.json"
done
diff -qr "$r/one" "$r/two"
for file in current.csv baseline.csv audit.json pins.json; do
    cmp "$r/two/$file" "$e/$file"
done
args=(--packages "$u/stage" --review "$r/two/review.json")
"$py" tools/pages/build.py "$r/review" "${args[@]}"
"$py" tools/pages/check.py "$r/review" "${args[@]}"
python3 "$e/readback.py" "$h/B310-seasonal/final/review" "$r/review"
"$py" "$t/verify.py" "$r/review" "$u/stage" "$u/run1/science" | cmp - "$p/readback.json"
"$py" "$t/check_comparisons.py" "$r/review" "$u/run1/science" |
    cmp - docs/work-packages/20261224-us-2027-station-charts/artifacts/values.json
node docs/work-packages/20261224-us-2027-seasonal/artifacts/readback.cjs "$r/review" "$u/stage"
(cd "$r/review" && find . -type f -print0 | LC_ALL=C sort -z | xargs -0 sha256sum) > "$r/review.sha256"
(cd "$r" && sha256sum --check "$OLDPWD/$e/manifest.sha256")
"$py" tools/pages/browser.py "$r/review"
```

Follow the B3.10 notebook replay for ordinary public, repeat, staged and
full builds, skipping its obsolete whole-site checksum. Run browser.py
for public, staged and full with --full only for the loopback full site.
Keep private files under the existing private user-data root.

```bash
python3 -m unittest discover -s tools/pages
uvx ruff check tools/pages "$t" "$e/readback.py"
uvx ruff format --check tools/pages "$t" "$e/readback.py"
node --check tools/pages/static/app.js
prettier --check tools/pages/static/{app.js,atlas.css,decisions.html,index.html}
GOPROXY=off go run github.com/rhysd/actionlint/cmd/actionlint@v1.7.7 .github/workflows/pages.yml
cargo fmt --check
cargo clippy --all-targets -- -D warnings
cargo test
```
