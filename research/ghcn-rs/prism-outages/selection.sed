s/((role='dev' AND outside) OR (role='test' AND NOT outside))/(role='test' AND NOT outside)/
s|20261228-h12/artifacts/sites.csv')|20261228-h12/artifacts/sites.csv' UNION SELECT station FROM '@P@/20261228-h13/artifacts/sites.csv')|
/^AND station IN .*element='relative_humidity'/p
/^AND station IN .*element='relative_humidity'/s/relative_humidity/dew_point_temperature/
