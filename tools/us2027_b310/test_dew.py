import unittest

import numpy as np
from available import select_dew


class DewSelection(unittest.TestCase):
    def test_weights_and_comparators(self):
        for ids, expected, n in [
            ([0, 1, 2], 11, 2),
            ([0, 1], 11, 2),
            ([0, 2], 10, 1),
            ([1, 2], 14, 1),
            ([0], 10, 1),
            ([1], 14, 1),
            ([2], 2, 1),
        ]:
            raw = np.repeat(np.array([10.0, 14.0, 2.0])[ids, None], 12, axis=1)
            actual = select_dew(ids, raw)
            np.testing.assert_equal(actual, np.full(12, expected))
            np.testing.assert_equal(np.isfinite(raw).sum(0), np.full(12, n))
