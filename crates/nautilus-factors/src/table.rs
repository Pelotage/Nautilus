//! Minimal CSV tables (no quoting).

use crate::FactorError;

/// A parsed CSV file: header plus rows of string fields.
#[derive(Debug, Clone, PartialEq)]
pub struct Table {
    /// File name the table was parsed from.
    pub file: String,
    /// Column names.
    pub header: Vec<String>,
    /// Data rows, each as long as the header.
    pub rows: Vec<Vec<String>>,
}

impl Table {
    /// Index of the column called `name`.
    pub fn column(&self, name: &str) -> Result<usize, FactorError> {
        self.header
            .iter()
            .position(|h| h == name)
            .ok_or_else(|| FactorError::MissingColumn {
                file: self.file.clone(),
                column: name.to_string(),
            })
    }
}

/// Parses comma-separated `text`; `file` is used in errors.
///
/// Trims `\r` and spaces around fields, skips empty and `#` lines, rejects `"`.
pub fn parse_csv(text: &str, file: &str) -> Result<Table, FactorError> {
    let mut header: Option<Vec<String>> = None;
    let mut rows = Vec::new();
    for (i, raw) in text.lines().enumerate() {
        let line = raw.trim_end_matches('\r');
        if line.trim().is_empty() || line.starts_with('#') {
            continue;
        }
        let n = i + 1;
        if line.contains('"') {
            return Err(FactorError::UnsupportedCsv {
                file: file.into(),
                line: n,
            });
        }
        let fields: Vec<String> = line.split(',').map(|f| f.trim().to_string()).collect();
        match &header {
            None => header = Some(fields),
            Some(h) if h.len() == fields.len() => rows.push(fields),
            Some(_) => {
                return Err(FactorError::RaggedRow {
                    file: file.into(),
                    line: n,
                });
            }
        }
    }
    let header = header.ok_or_else(|| FactorError::Manifest(format!("{file} has no header")))?;
    Ok(Table {
        file: file.into(),
        header,
        rows,
    })
}

/// Parses `table.rows[row][col]` as a finite `f64`.
pub fn parse_f64(table: &Table, row: usize, col: usize, file: &str) -> Result<f64, FactorError> {
    table.rows[row][col]
        .parse::<f64>()
        .ok()
        .filter(|v| v.is_finite())
        .ok_or_else(|| FactorError::BadNumber {
            file: file.into(),
            line: row + 1,
            column: table.header[col].clone(),
        })
}
