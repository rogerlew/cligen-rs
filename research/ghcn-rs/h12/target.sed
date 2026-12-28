/^    for i in (0..N).filter(|\&i| o.missing(i)) {/i\
    let short = policy::short_gaps(&local.dew);
s@fn one(c: &ContextData, id: &str, out: &Path)@fn one(c: \&ContextData, id: \&str, out: \&Path, continental: bool)@
s@one(\&c, id, \&stage)@one(\&c, id, \&stage, sites[id].covered)@
