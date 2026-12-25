"""Fixtures for the roster, spatial and inventory screens."""

import unittest

from screen import dates, depth_keys, distance, rain_points, roster


class Tests(unittest.TestCase):
    def test_calendar(self):
        days = dates()
        self.assertEqual(
            (days[0], days[12], days[-1]), ("19910115", "20030115", "20200615")
        )
        self.assertEqual(len(set(days)), 30)

    def test_key(self):
        for header in [
            "ID,NAME,LON,LAT,ELEV(m),Network,stnid",
            "Station,Name,Longitude,Latitude,Elevation(m),Network,station_id",
        ]:
            data = (
                f"provided input data\n{header}\n000123,X,-96,31,122,COOP,1\n".encode()
            )
            keys, positions, missing = roster(data)
            self.assertEqual(missing, 0)
            incomplete = data + b",Unnamed,-96,31,123\n"
            with self.assertRaises(ValueError):
                roster(incomplete)
            self.assertEqual(
                roster(incomplete, historical=True)[1:], ([(-96, 31), (-96, 31)], 1)
            )
            self.assertTrue(keys & {("COOP", "000123")})
            self.assertFalse(
                keys & {("WBAN", "000123"), ("COOP", "123"), ("COOP", "1")}
            )
            self.assertEqual(positions, [(-96, 31)])
            with self.assertRaises(ValueError):
                roster(data.replace(b"Network", b"State"))
            with self.assertRaises(ValueError):
                roster(data.replace(b"-96", b"nan"))

    def test_window(self):
        rows = [
            "a 31 -96 PRCP 1971 1990",
            "b 31 -96 TMAX 1991 2020",
            "c 31 -96 PRCP 2020 2022",
            "d 31 -96 PRCP 2021 2022",
            "e 31 -96 PRCP 1985 1991",
        ]
        self.assertEqual(list(rain_points(rows)), [(-96, 31), (-96, 31)])

    def test_distance(self):
        self.assertLess(distance((-96, 31), (-96.01, 31)), 1)
        self.assertGreater(distance((-96, 31), (-96, 31.01)), 1)
        self.assertEqual(
            depth_keys({"coop_at_time": "000123", "wban": "", "icao": "KAUY"}),
            {("COOP", "000123"), ("ASOS", "KAUY")},
        )


if __name__ == "__main__":
    unittest.main()
