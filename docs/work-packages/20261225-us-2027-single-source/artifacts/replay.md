# Reproduce the 2027.b6.6 snapshot

Run the [acquisition and preflight](acquisition.md) in the same shell
first. Keep the [reviewed station run](../../20261225-us-2027-elevations/artifacts/replay.md)
under B310-1/elevations/one and its six staged packages under
B310-1/elevations/stage. Use the pinned executable from the previous run.
The original B310 extension receipts in inputs.json describe the parent.
Use [grid_reads.json](grid_reads.json) for the daily arrays, annual
gridMET files and full native summaries used by this revision.

```bash
u=$HOME/.local/share/cligen-rs/B310-1
parent="$u/elevations"
r=$(mktemp -d "$u/single-source/replay.XXXXXXXX")
for run in "$r/one" "$r/two"; do
    "$py" "$t/available.py" "$parent/one" "$run"
    "$py" "$t/grades.py" "$run/science"
    "$py" "$t/export.py" "$run/science" "$run/export"
    "$py" "$t/regions.py" "$run/science" "$run/export" "$run/regional"
done
diff -qr "$r/one" "$r/two"
run="$r/one"
for f in "$run"/science/{available.json,grid_reads.json,coverage.json,revision.csv} "$run"/export/{inputs,releases}.json "$run"/regional/{station_normals,windows}.json; do
    cmp "$f" "$a/$(basename "$f")"
done
cmp "$run/science/support.json" "$a/sparse.json"
sha256sum "$run/comparisons.json" | cut -d' ' -f1 | cmp - "$a/comparisons.sha256"
"$py" "$a/movement.py" "$parent/one/science" "$run/science" | cmp - "$a/movement.json"
mkdir "$r/stage"
cp -r "$parent/stage"/2027.* "$run/export"/2027.* "$r/stage/"
"$py" tools/us2027_b38/replay.py "$r/stage" "$r/projects" | cmp - "$a/project.json"
B6_PACKAGES="$r/stage" "$py" -m unittest discover -s tools/us2027_b6
"$py" "$a/smoke.py" "$r/stage" 2027.b6.5 | cmp - "$a/prior-smoke.json"
"$py" "$a/smoke.py" "$r/stage" 2027.b6.6 | cmp - "$a/smoke.json"
args=(--packages "$r/stage" --review "$run/comparisons.json")
"$py" tools/pages/build.py "$r/review" "${args[@]}"
"$py" tools/pages/check.py "$r/review" "${args[@]}"
python3 "$a/check.py" "$parent/next/review" "$r/review" "$r/stage" | cmp - "$a/check.json"
"$py" "$t/verify.py" "$r/review" "$r/stage" "$run/science" | cmp - "$a/readback.json"
"$py" "$t/check_comparisons.py" "$r/review" "$run/science" | cmp - "$a/values.json"
(cd "$r/review" && find . -type f -print0 | LC_ALL=C sort -z | xargs -0 sha256sum) > "$r/review.sha256"
(cd "$r" && sha256sum --check "$OLDPWD/$a/manifest.sha256")
"$py" tools/pages/browser.py "$r/review"
```

Repeat the public, repeat, staged and local full builds, browser checks
and [color verification](../../20261224-us-2027-precip-map/package.md#verification)
with the new stage. Keep the full diagnostic build on loopback. Only the
review build belongs on the private preview. Never commit daily samples,
station archives or comparison bundles.
