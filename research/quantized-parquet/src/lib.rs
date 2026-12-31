//! Shared input loader, experimental encoders and frozen bounded-linear writer.
pub mod codec;
pub mod input;
pub mod precision;
use parquet::arrow::arrow_reader::ParquetRecordBatchReaderBuilder as Reader;
