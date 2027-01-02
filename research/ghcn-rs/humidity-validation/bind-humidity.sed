s@20261228-humidity/artifacts@20261228-humidity-validation/artifacts@
s@^mod score;@mod policy;@
s@humidity/score.rs@humidity/policy.rs@
s@341888@306824@
/let offsets = include_str!(/,/^    );/c\
    let offsets = record!("offsets.csv");
s@== 47@== 64@
s@== 38@== 48@
s@== 319@== 413@
s@input.sha256@cache.sha256@
s@"C" | "D"@"V13" | "V14"@
/^        \[cmd, root, c, d\]/,/^        }/d
s@predict INPUTS OUTPUT C|D or score FIXTURE C_RESULTS D_RESULTS@predict INPUTS OUTPUT V13|V14@
/^    west: usize,/d
/^                west,$/d
