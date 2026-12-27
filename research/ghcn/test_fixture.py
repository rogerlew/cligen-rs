import numpy as np

from .archive import NA
from .fixture import mask


def test_mask_is_internal_reproducible_and_only_hides_measurements():
    x = np.full((3, 2000), 12, np.int32)
    x[0, :120] = x[1, 1600:] = x[2, 550:570] = NA
    hidden, cases = mask("USC00226009", x, [2, 4, 15])
    assert np.array_equal(hidden, mask("USC00226009", x, [2, 4, 15])[0])
    assert np.all(x[hidden] != NA)
    assert not hidden[:, :121].any() and not hidden[:, 1599:].any()
    assert (hidden.sum(axis=0) == 3).any()
    assert len(cases) > 0
