# V16 and V17 refit the same restricted T14 and T13 controls as V15.
cp "$h/taper.rs" "$t/"
sed -i '' 's/\[usize; 3\] = \[13, 14, 15\]/[usize; 5] = [13,14,15,16,17]/' "$t/validation.rs"
sed -i '' 's/8 | 14 | 15/8 | 14..=17/;s/if k==15 {"extrema"}/if k>=15 {"extrema"}/' "$t/validate_predict.rs"
sed -i '' '
/mod outage;/a\
#[path="taper.rs"] mod taper;
/^    fn predict(.*method: usize).*{/a\
        let variant=method;\
        let method=if matches!(variant,16|17) {14} else {variant};
 /outage::restore(.*fallback).*;/a\
        if matches!(variant,16|17) {taper::apply(\&self.grid[id],site.west,x,\&mut pred,\&fallback,variant==17)?;}
' "$t/model.rs"
sed -i '' 's/kind=="V15"/kind!="V14"/' "$s/humidity/model.rs"
