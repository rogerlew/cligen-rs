# Daily source qualification

**Pre-access review, 2026-12-24.** Retained as the acquisition design.
See the [observed identifiers](contract.md), [source receipts and
decisions](results.md) and [reproduction record](replay.md) for execution.

## Primary source

PRISM's [bulk explorer](https://prism.oregonstate.edu/explorer/bulk.php)
lists the seven needed variables and an 800 m option. The
[dataset description](https://prism.oregonstate.edu/documents/PRISM_datasets.pdf#page=1)
documents horizontal daily solar coverage from 1981. Request metric
daily time series at 30 arcseconds, using the native cell containing the
donor coordinate. Use AN81d for the proposed 1981–2020 pilot. Preserve
the returned cell and elevation. Never substitute monthly normals,
a point interpolation or terrain-adjusted solar radiation.

Use the [A3 field example](../../20261223-a3-observed-parquet/artifacts/prism-vpd.yaml)
for names and units only. The [WEPPpy bulk request](https://github.com/rogerlew/wepppy/blob/ef5fa09bcb5f9050331274dc59f9f7b14ed88259/wepppy/climates/prism/_bulk_protocol.py#L15-L17)
lacks both deficits. The separate [point client](https://github.com/rogerlew/wepppy/blob/ef5fa09bcb5f9050331274dc59f9f7b14ed88259/wepppy/climates/prism/daily_client.py#L31-L59)
requests deficits but omits solar and floors dew point. Neither is the
complete raw source required here. Check the official bulk response for
one New Meadows fit year including February 29 before expanding. Verify
the seven columns, declared units, native cell, labels and missing-value
codes. If bulk lacks a field, check the matching official grid for the
same release, cell and dates. Record the exact obstacle if unavailable.
No change to WEPPpy's cache or project paths is needed for this study.

## Comparator and independent evidence

[gridMET documentation](https://www.climatologylab.org/gridmet.html)
describes a nominal day beginning at 07 UTC and the use of PRISM
anomalies in parts of its temperature and precipitation record. PRISM
uses a [day ending at 12 UTC](https://prism.oregonstate.edu/documents/PRISM_datasets.pdf#page=13).
Select the corresponding native gridMET cell at each donor location.
Preserve its distinct cell geometry, date window, version and units.
Use within-product distributions. A date label cannot establish that
two daily aggregates measure the same event.

The older WEPPpy [point](https://github.com/rogerlew/wepppy/blob/5cadfcc7e043dbe95c93381aa0b4c00e4d65f077/wepppy/climates/gridmet/gridmet_singlelocation_client.py#L141-L154)
and [interpolation](https://github.com/rogerlew/wepppy/blob/5cadfcc7e043dbe95c93381aa0b4c00e4d65f077/wepppy/climates/gridmet/client.py#L490-L503)
paths floored derived dew point at Tmin. The separate WEPPpy package
`20261224_gridmet_dewpoint` moves this adjustment to legacy text.
For A4b acquire fresh native-cell inputs. Use MetPy's
`dewpoint_from_relative_humidity` on (Tmin + Tmax)/2 in °C and
(RHmin + RHmax)/2 in percent without the adjustment. Require agreement
with the declared derivation and preserve the supplied RH pair. Record
both version and input hashes. The scalar is a diagnostic derived from
the same inputs. Use the native daily mean shortwave
column in W/m² for this comparator, avoiding a second conversion from
the prepared langley column.

PRISM can use [minimum RH in solar interpolation](https://prism.oregonstate.edu/documents/PRISM_datasets.pdf#page=13).
The products therefore inform model development. Their agreement cannot
establish independent physical skill. Reserve that claim for a later
evaluation with eligible independent station measurements.

## Pilot boundaries

The [pilot manifest](pilot.json) pins three US A4a station files and
their header coordinates. New Meadows and Mt Wilson exercise different
A4a saturation frequencies. Repeat the frozen method at Fish Springs
without selecting settings there. Jeogla lies outside CONUS. These
familiar fixtures cannot serve as fresh scientific confirmation.

For each extraction store request and retrieval dates, license and
retention terms, grid identity, release, units, raw and normalized
digests, calendar transform, masks and source role. Check inherited
exposure metadata before access. Do not use a cached project build,
sealed record or observed target as a shortcut.
