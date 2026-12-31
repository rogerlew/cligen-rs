//! Fetch only selected column chunks. Validate page envelopes before Arrow
//! allocates decompression buffers and give each scan an immutable snapshot.
use super::*;
use bytes::Bytes;
use parquet::{
    arrow::{arrow_reader::ParquetRecordBatchReaderBuilder, ProjectionMask},
    errors::{ParquetError, Result as PResult},
    file::{
        metadata::ColumnChunkMetaData,
        reader::{ChunkReader, Length},
    },
};
use polars_parquet_format::{thrift::protocol::TCompactInputProtocol, PageHeader, PageType};
use std::{
    collections::BTreeMap,
    io::{Cursor, SeekFrom},
};
#[derive(Default)]
struct Chunks {
    end: u64,
    bytes: BTreeMap<u64, Bytes>,
}
impl Length for Chunks {
    fn len(&self) -> u64 {
        self.end
    }
}
impl Chunks {
    fn at(&self, start: u64) -> PResult<Bytes> {
        self.bytes
            .range(..=start)
            .next_back()
            .and_then(|(&offset, data)| {
                let i = usize::try_from(start - offset).ok()?;
                (i < data.len()).then(|| data.slice(i..))
            })
            .ok_or_else(|| ParquetError::EOF("outside selected chunk".into()))
    }
}
impl ChunkReader for Chunks {
    type T = Cursor<Bytes>;
    fn get_read(&self, start: u64) -> PResult<Self::T> {
        Ok(Cursor::new(self.at(start)?))
    }
    fn get_bytes(&self, start: u64, len: usize) -> PResult<Bytes> {
        let b = self.at(start)?;
        if len > b.len() {
            return Err(ParquetError::EOF("truncated page".into()));
        }
        Ok(b.slice(..len))
    }
}
fn size(v: i64) -> Result<usize> {
    usize::try_from(v).map_err(format)
}
fn charge(left: &mut usize, n: usize) -> Result<()> {
    *left = left
        .checked_sub(n)
        .ok_or_else(|| Error::new(Kind::Limit, "year", "chunk budget"))?;
    Ok(())
}
fn count(h: &PageHeader, rows: i32) -> Result<i32> {
    match h.type_ {
        PageType::DICTIONARY_PAGE => {
            let d = h
                .dictionary_page_header
                .as_ref()
                .ok_or_else(|| format("dictionary"))?;
            check(
                (0..=rows).contains(&d.num_values),
                "page",
                "dictionary count",
            )?;
            Ok(0)
        }
        PageType::DATA_PAGE => Ok(h
            .data_page_header
            .as_ref()
            .ok_or_else(|| format("missing data header"))?
            .num_values),
        PageType::DATA_PAGE_V2 => {
            let d = h
                .data_page_header_v2
                .as_ref()
                .ok_or_else(|| format("missing v2 header"))?;
            check(
                d.num_rows == d.num_values && (0..=d.num_rows).contains(&d.num_nulls),
                "page",
                "row count",
            )?;
            let levels = i64::from(d.definition_levels_byte_length)
                + i64::from(d.repetition_levels_byte_length);
            check(
                d.repetition_levels_byte_length == 0
                    && (0..=i64::from(h.compressed_page_size.min(h.uncompressed_page_size)))
                        .contains(&levels),
                "page",
                "levels",
            )?;
            Ok(d.num_values)
        }
        _ => Err(format("unsupported page")),
    }
}
fn pages(mut bytes: &[u8], rows: i32, limit_bytes: usize, mut expanded: usize) -> Result<()> {
    let mut left = rows;
    while !bytes.is_empty() {
        let before = bytes.len();
        let h = PageHeader::read_from_in_protocol(&mut TCompactInputProtocol::new(
            &mut bytes,
            limit_bytes,
        ))
        .map_err(format)?;
        let raw = size(h.uncompressed_page_size.into())?;
        let n = size(h.compressed_page_size.into())?;
        limit(n.max(raw) <= limit_bytes, "page")?;
        charge(&mut expanded, before - bytes.len() + raw)?;
        let values = count(&h, rows)?;
        check((0..=left).contains(&values), "page", "row count")?;
        left -= values;
        bytes = bytes.get(n..).ok_or_else(|| format("short page"))?;
    }
    check(left == 0 && expanded == 0, "page", "chunk totals")
}
fn bounds(c: &ColumnChunkMetaData, end: u64, rows: i64) -> Result<(u64, usize, usize)> {
    check(
        c.file_path().is_none() && c.num_values() == rows,
        "chunk",
        "external or invalid count",
    )?;
    let at = c.dictionary_page_offset().unwrap_or(c.data_page_offset());
    let start = u64::try_from(at).map_err(format)?;
    let len = size(c.compressed_size())?;
    check(
        start >= 4 && start.checked_add(len as u64).is_some_and(|v| v <= end),
        "chunk",
        "offset",
    )?;
    check(
        (start..start + len as u64).contains(&u64::try_from(c.data_page_offset()).map_err(format)?),
        "chunk",
        "data offset",
    )?;
    Ok((start, len, size(c.uncompressed_size())?))
}
impl StationReader {
    fn chunks(&self, i: usize, projection: &ProjectionMask) -> Result<Chunks> {
        let g = self.arrow.metadata().row_group(i);
        let mut chunks = Chunks {
            end: self.footer_start,
            ..Default::default()
        };
        let mut budget = self.limits.year_bytes;
        for (col, c) in g.columns().iter().enumerate() {
            if !projection.leaf_included(col) {
                continue;
            }
            let (at, n, expanded) = bounds(c, self.footer_start, g.num_rows())?;
            charge(&mut budget, n.max(expanded))?;
            let mut bytes = vec![0; n];
            {
                let mut file = self.input.lock().map_err(io)?;
                file.seek(SeekFrom::Start(at)).map_err(io)?;
                file.read_exact(&mut bytes).map_err(io)?;
            }
            pages(
                &bytes,
                g.num_rows() as i32,
                self.limits.page_bytes,
                expanded,
            )?;
            check(
                chunks.bytes.insert(at, bytes.into()).is_none(),
                "chunk",
                "duplicate offset",
            )?;
        }
        Ok(chunks)
    }
    pub(super) fn batch(&self, i: usize, q: Query) -> Result<RecordBatch> {
        let indices = rows::columns(q)
            .into_iter()
            .map(|key| self.arrow.schema().index_of(key).map_err(format))
            .collect::<Result<Vec<_>>>()?;
        let projection = ProjectionMask::leaves(self.arrow.parquet_schema(), indices);
        let chunks = self.chunks(i, &projection)?;
        let mut r = ParquetRecordBatchReaderBuilder::new_with_metadata(chunks, self.arrow.clone())
            .with_row_groups(vec![i])
            .with_projection(projection)
            .with_batch_size(366)
            .build()
            .map_err(format)?;
        let b = r
            .next()
            .ok_or_else(|| format("empty year"))?
            .map_err(format)?;
        check(
            b.num_rows() as i64 == self.arrow.metadata().row_group(i).num_rows()
                && r.next().is_none(),
            "year",
            "batch length",
        )?;
        Ok(b)
    }
}
