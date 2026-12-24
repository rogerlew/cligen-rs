import unittest

import numpy as np
from persistence import decompose


class TestPooling(unittest.TestCase):
    def test_hand(self):
        # Numerators 20,80,90 with denominators 100,200,150.
        w, omit, tied = decompose(
            np.array([[0.2, 0.4, 0.6]]),
            np.array([[190 / 450, 280 / 600, 5 / 11, 0.28]]),
        )
        self.assertFalse(tied.any())
        np.testing.assert_allclose(w[0], np.array([3, 2, 6]) / 11)
        np.testing.assert_allclose(omit[0], [0.55, 7 / 15, 0.28])
        np.testing.assert_allclose(
            (w * ([0.2, 0.4, 0.6] - np.array([0.3]))).sum(), 5 / 11 - 0.3
        )

    def test_ties(self):
        r = np.array([[0.4, 0.4, 0.4], [0.2, 0.2, 0.6]])
        w, omit, tied = decompose(r, np.array([[0.4] * 4, [1 / 3, 0.4, 0.4, 0.2]]))
        np.testing.assert_array_equal(tied, [True, False])
        np.testing.assert_allclose(omit[0], 0.4)
        np.testing.assert_allclose(w[0], 0)
        np.testing.assert_allclose(w[1], [0.375, 0.125, 0.5])

    def test_direct_counts(self):
        # Compute pooled probabilities from integer counts without using
        # the inverse formula or its mass table.
        rng = np.random.default_rng(34)
        previous = rng.integers(30, 900, size=(5000, 3))
        repeated = rng.integers(0, previous + 1)

        def pool(m):
            return (repeated @ m) / (previous @ m)

        observed = np.column_stack(
            [pool(m) for m in ([1, 1, 1], [1, 1, 2], [3, 1, 4], [3, 1, 0])]
        )
        shares, omit, tie = decompose(repeated / previous, observed)
        self.assertFalse(tie.any())
        correct = previous * [3, 1, 4]
        np.testing.assert_allclose(
            shares, correct / correct.sum(axis=1, keepdims=True), atol=1e-10, rtol=0
        )
        for i, m in enumerate(([0, 1, 4], [3, 0, 4], [3, 1, 0])):
            np.testing.assert_allclose(omit[:, i], pool(m), atol=1e-10, rtol=0)

    def test_invalid(self):
        for v in (np.nan, 1.5, -1, 0.8):
            with self.assertRaises((AssertionError, ValueError)):
                decompose(
                    np.array([[0.2, 0.4, 0.6]]),
                    np.array([[190 / 450, 280 / 600, 5 / 11, v]]),
                )


if __name__ == "__main__":
    unittest.main()
