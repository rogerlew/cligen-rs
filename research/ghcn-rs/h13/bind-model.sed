/let branch=policy::branch/d
s/for (k, source) in \[.*\] {/for (k, (temp,dew)) in policy::predictions(continental,c.prism.contains_key(id),gaps[i],raw,\&models) {/
s/let (temp,dew)=models\[source\];/ /
