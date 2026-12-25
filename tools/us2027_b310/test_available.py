import unittest

import model as m
import numpy as np
from available import parameters


class Rain(unittest.TestCase):
    def test_available(self):
        m.calendar = m.Calendar(True)
        for ids, depth in [
            ([0, 1], 1.25),
            ([0, 2], 1),
            ([2], 3),
            ([1], 2),
            ([1, 2], 2),
            ([0, 1, 2], 1.25),
        ]:
            x = np.arange(len(m.WINDOW)) % 3 * 1.0
            st = m.sample({i: [x * (i + 1)] for i in ids}, np.ones(360, bool), "P")
            y = parameters(st)
            np.testing.assert_allclose(
                y[:, 0] * y[:, 5], depth * st.values[0, :, 6] / (ids[0] + 1)
            )
            if len(ids) == 3:
                np.testing.assert_allclose(
                    y,
                    m.parameters(
                        st.blend(np.zeros(3), "rain"), st.counts, st.values, m.ODDS
                    ),
                )
