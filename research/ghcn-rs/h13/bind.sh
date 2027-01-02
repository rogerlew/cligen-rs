#!/bin/bash
# Generate a fresh trial launcher alongside the ignored outputs. Preserve
# the previous source lock. Only the six-arm writer changes inference.
set -euo pipefail
r=research/ghcn-rs
old=$r/humidity-validation
h=$r/h13
out=$1
[[ "$out" == /* ]] || exit 2
mkdir "$out"
for name in geo.sh build.sh prepare.sh pack.sh predict.zsh stage.sh score.sh blind.sh select.sh prism.sh bulk.rs pack.sql project.sql preflight.sql bind-humidity.sed bind-model.sed; do
  sed -f "$h/calendar.sed" "$old/$name" | sed \
    -e 's/20261228-humidity-validation/20261228-h13/g' \
    -e 's/H6, H9 and H10/H6, H9, H10, H11, H12 and H13/' \
    -e 's/ghcn-h10/ghcn-h13/g' \
    -e 's/413/403/g;s/349/339/g;s/890/870/g' \
    -e 's/1421280000 1452816000 1484438400 1515974400/1042588800 1074124800 1105747200 1137283200/' \
    -e 's@\$PWD/research/ghcn-rs/humidity-validation@$(cd "$(dirname "$0")" \&\& pwd)@g' \
    -e 's@\$r/humidity-validation@$(cd "$(dirname "$0")" \&\& pwd)@g' > "$out/$name"
done
# select.sh changes directory before the SQL runs. Resolve the path first.
sed -i '' -e '3i\
protocol=$(cd "$(dirname "$0")" \&\& pwd)
' -e 's@$(cd "$(dirname "$0")" \&\& pwd)/selection.sql@$protocol/selection.sql@' "$out/select.sh"
sed -f "$h/calendar.sed" -f "$h/selection.sed" "$old/selection.sql" > "$out/selection.sql"
sed -i '' -f "$h/bind-model.sed" "$out/bind-model.sed"
cat "$h/target.sed" >> "$out/bind-model.sed"
cp "$h/roster.sql" "$out/"
cat >> "$out/select.sh" <<'EOF'
sed "s|@P@|$p|g" "$protocol/roster.sql" |duckdb -no-agent -batch -bail :memory:
cmp cohorts.csv "$p/20261228-h13/artifacts/cohorts.csv"
EOF
cp "$h/policy.rs" "$h/blind.sql" "$h/score.sql" "$out/"
chmod +x "$out/"*sh
