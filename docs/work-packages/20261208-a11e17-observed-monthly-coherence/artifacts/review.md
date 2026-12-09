# Review

Status: GO TO DIAGNOSTIC CLOSURE — no unresolved P0/P1

The exact-source and replay receipts bind the corrected record-length-matched
analysis and every predecessor input. Calendar preflight authenticated 1,200
candidate-fit, 240 fit-validation, and 20 development objects. Confirmation
access is false throughout.

Candidate-fit and fit-validation distributions reproduce closely at both 30
years and matched 15-year halves, so the reference distribution itself is
stable. Development records have normal aggregate leading-mode strength but a
different month-pair arrangement. Their matrices remain far from simple
regime medians even against 15-year references; that is compatible with
station/period heterogeneity and demonstrates why a regime median is an
inadequate station proxy. It does not establish that the 16-year Daymet matrix
is noise-free ground truth.

The finite-history caveat is material: resampled target matrices have median
self-RMSE `0.19668`. Nevertheless, using the same resampled target for every
paired stream leaves the A11E16 error ratio wholly above one in the frozen
central 95% envelope (`1.12322`--`1.20048`). The transferred loading adds useful
adjacent-month correlation but overshoots longer separations, especially lag
two and lag six. The coherence penalty is therefore robust to this proxy
sensitivity analysis.

The proposed tradeoff is not supported. Point associations between annual
gain and coherence penalty are negative, while station-bootstrap uncertainty
includes zero. A11E15's small target-fitted coherence gain is itself
proxy-sensitive, as expected for a parameter fitted to the evaluation target.

GO to diagnostic closure as `COHERENCE_PENALTY_RESAMPLING_ROBUST`. Retain the
A11E16 terminal campaign disposition. No new estimator, relaxed gate,
confirmation access, production integration, or default follows from this
diagnostic.
