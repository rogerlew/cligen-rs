# Post-fit timing diagnostic

The [nominal alignment](protocol.md) treats SRADV as an hour ending at the supplied AWDB timestamp. The archive was requested with `periodRef=END`. However, SRADV at 1001:AK:SNTL on 2016-06-15 gave identical results with START and END. The same occurred in Report Generator. This probe does not resolve the instrument clock.

After selection we found that 35 of 36 sites correlated better with later ERA5 hours. The median difference between measured and ERA5 centers of energy was −1.009 h. Propose a single sensitivity check, treating the AWDB timestamp as the start of the reported solar interval. Do not change the source, the screen, the published clock or the methods. No per-site tuning.

Use the same physical readings and forecasts from the same frozen Rust kernel. Translate the masked inputs and the blocks one hour later. Remove any context hour outside the S8 air record. Require identical hidden answers and no overlap with visible inputs. Compare L0, L3 and L5 to their nominal runs on all verified targets and the union of both light windows. Report station-balanced MAE, RMSE, bias and wins. These are spent development targets. A better result justifies testing the alternative clock on independent data. It cannot establish how the instruments were timestamped.
