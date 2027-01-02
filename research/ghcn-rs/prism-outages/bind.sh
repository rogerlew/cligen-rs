#!/bin/bash
# Use the H13 binder without altering its locked source or launchers.
set -euo pipefail
h=research/ghcn-rs/prism-outages
out=$1
[[ "$out" == /* ]] || exit 2
research/ghcn-rs/h13/bind.sh "$out"
for f in "$out"/*; do
    sed -i '' -f "$h/calendar.sed" "$f"
done
sed -i '' -f "$h/selection.sed" "$out/selection.sql"
sed -i '' 's/ -eq 65/ -eq 49/' "$out/geo.sh"
sed -i '' 's/)=64/)=48/g;s/ WHERE element<>.temperature.//' "$out/preflight.sql"
sed -i '' 's/"precipitation", 64/"precipitation", 48/' "$out/bulk.rs"
sed -i '' 's/== 64/== 48/g;s/"V13" | "V14"/"V13" | "V14" | "V15"/;s/OUTPUT V13|V14/OUTPUT V13|V14|V15/' "$out/bind-humidity.sed"
sed -i '' 's/daily prism;do/daily prism extrema moisture;do/;s/daily|prism)/daily|prism|extrema|moisture)/; /esac/a\
   if [[ $f = extrema || $f = moisture ]]; then source="$source, partial outage, missing labels 3-4 13-19 26 modulo 32"; fi
' "$out/pack.sh"
sed -i '' 's/daily hourly era prism stations/daily hourly era prism extrema moisture stations/' "$out/stage.sh"
cat "$h/mask.sql" >> "$out/pack.sql"
sed -i '' '/^rustfmt/i\
bash "$h/patch.sh" "$s" "$h"
' "$out/prepare.sh"
cp "$h"/{roster.sql,patch.sh,outage.rs,predict.zsh,project.sql,blind.sql,score.sql} "$out/"
chmod +x "$out/"*sh
sed -i '' -e "s/element='dew_point_temperature' OR list_count(x)/list_count(x)/" \
    -e "s/countif(element='temperature')=48/countif(element='dew_point_temperature')=48 AND countif(element='temperature')=48/" "$out/preflight.sql"
sed -i '' '/implementation.sha256/a\
    (cd "$r" && shasum -a256 -c "$a/protocol.sha256" >/dev/null)
' "$out/score.sh"
