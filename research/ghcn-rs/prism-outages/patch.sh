#!/bin/bash
# Apply after the pinned H13 calendar and roster bindings in an isolated build.
set -euo pipefail
s=$1
h=$2
t=$s/temperature
cp "$h/outage.rs" "$t/"
sed -i '' 's/sites.len() == 64/sites.len() == 48/;s/METHODS: \[usize; 6\] = \[2, 6, 7, 8, 13, 14\]/METHODS: [usize; 3] = [13, 14, 15]/' "$t/validation.rs"
sed -i '' '
s/matches!(k, 8 | 14)/matches!(k, 8 | 14 | 15)/
s/v::table(dir, "daily")/v::table(dir, if k==15 {"extrema"} else {"daily"})/
s/route(k, site.covered)/route(if k==15 {14} else {k}, site.covered)/
' "$t/validate_predict.rs"
sed -i '' '
/^mod chained;/a\
#[path="outage.rs"] mod outage;
/let lo = x.get(i).context("missing temperature")/i\
            if prism \&\& x.get(i).is_none() \&\& y.get(i).is_none() { rows.push([f64::NAN;2]); i+=1; continue; }
/let g = grid\[label(d)\];/a\
            if !g[0].is_finite() { continue; }
/^fn constrain(/a\
    coverage: Option<\&[[f64;2]]>,
/^fn constrain(/,/^}$/ {
  /for d in days(west) {/a\
        if coverage.is_some_and(|grid| !outage::available(grid,d,west)) {continue;}
}
s/constrain(x, /constrain(Some(\&self.grid[id]),x, /
s/constrain(\&x,/constrain(None,\&x,/
' "$t/model.rs"
sed -i '' '/^        for (i, v) in pred.into_iter().enumerate() {/i\
        if method==14 \&\& self.grid[id].iter().any(|g|g[0].is_nan()) {\
            let fallback=self.predict(id,site,x,13)?;\
            outage::restore(\&self.grid[id],site.west,self.axis.start,x,\&mut pred,\&fallback)?;\
        }
' "$t/model.rs"
sed -i '' 's/let starts = days(west).collect/let starts = days(west).filter(|\&d|outage::available(grid,d,west)).collect/' "$t/chained.rs"
sed -i '' '
s/kind *== *"V14"/kind!="V13"/g
s/frame(dir, \&pins, "prism")/frame(dir, \&pins, if kind=="V15" {"moisture"} else {"prism"})/
s/continental,c.prism.contains_key(id),gaps/continental,c.prism.get(id).is_some_and(|g|g[(i+20)\/24].is_finite()),gaps/
 /fn daily(/,/^}$/ {
 /for i in days(12) {/a\
        if !grid[label(i)].is_finite() {continue;}
 }
' "$s/humidity/model.rs"
