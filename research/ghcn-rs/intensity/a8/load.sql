.bail on
SET memory_limit='5GB';
SET threads=8;
COPY (FROM read_csv('scores/*.generated',header=false,auto_detect=false,columns={
'station':'VARCHAR','rep':'INT','y':'INT','m':'INT','dom':'INT','p':'DOUBLE','t':'DOUBLE','a':'DOUBLE',
'ld':'DOUBLE','lr':'DOUBLE','lc':'DOUBLE','li':'DOUBLE','le':'DOUBLE','lp':'DOUBLE','bd':'DOUBLE',
'br':'DOUBLE','bc':'DOUBLE','bi':'DOUBLE','be':'DOUBLE','bp':'DOUBLE','long_d':'INT','cap':'INT',
'floor_r':'INT','residual':'DOUBLE'})) TO 'generated.parquet' (FORMAT PARQUET);
SET threads=1;
COPY (FROM read_csv('scores/*.paired',header=false,auto_detect=false,columns={
'station':'VARCHAR','y':'INT','m':'INT','dom':'INT','model':'VARCHAR','span_h':'DOUBLE','wet_h':'DOUBLE','multi':'INT','rel':'DOUBLE',
'i50':'DOUBLE','i90':'DOUBLE','i99':'DOUBLE','im':'DOUBLE','e50':'DOUBLE','em':'DOUBLE','ei50':'DOUBLE','eim':'DOUBLE',
'd50':'DOUBLE','dm':'DOUBLE','tm':'DOUBLE','cm':'DOUBLE','one':'DOUBLE','limited':'DOUBLE','instant':'DOUBLE','residual':'DOUBLE'}))
 TO 'matched.parquet' (FORMAT PARQUET);
