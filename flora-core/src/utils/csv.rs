//! Minimal RFC 4180 CSV serialization and parsing.
//!
//! The subset is deliberate: comma separators, double-quote quoting with
//! `""` escaping, CRLF or LF record separators, and an optional UTF-8 BOM.
//! It is enough for spreadsheet round-trips of task data without pulling a
//! new dependency into the workspace.

use crate::error::{Error, Result};

/// Escapes one CSV field, quoting it only when it contains a comma, quote,
/// CR or LF. Embedded quotes are doubled.
#[must_use]
pub fn escape_field(value: &str) -> String {
    if value.contains([',', '"', '\n', '\r']) {
        format!("\"{}\"", value.replace('"', "\"\""))
    } else {
        value.to_owned()
    }
}

/// Serializes one CSV record (without the trailing newline).
#[must_use]
pub fn write_row(fields: &[&str]) -> String {
    fields
        .iter()
        .map(|field| escape_field(field))
        .collect::<Vec<_>>()
        .join(",")
}

/// Characters a spreadsheet may interpret as the start of a formula.
const FORMULA_PREFIXES: [char; 4] = ['=', '+', '-', '@'];

/// Prefixes `'` when the value would be interpreted as a spreadsheet formula
/// (CWE-1236). Pair with [`restore_formula`] on import.
#[must_use]
pub fn neutralize_formula(value: &str) -> String {
    if value.starts_with(FORMULA_PREFIXES) {
        format!("'{value}")
    } else {
        value.to_owned()
    }
}

/// Reverses [`neutralize_formula`].
///
/// A value that legitimately starts with `'` followed by a formula character
/// is indistinguishable from a neutralized one and loses the quote; that
/// ambiguity is inherent to the mitigation and is documented.
#[must_use]
pub fn restore_formula(value: &str) -> &str {
    value
        .strip_prefix('\'')
        .filter(|rest| rest.starts_with(FORMULA_PREFIXES))
        .unwrap_or(value)
}

/// Parses RFC 4180 CSV into records.
///
/// Blank trailing lines are ignored; a record with a single empty field in
/// the middle of the file is preserved. An unterminated quoted field is a
/// validation error.
///
/// # Errors
/// Returns [`Error::Validation`] when a quoted field is not closed.
pub fn parse(input: &str) -> Result<Vec<Vec<String>>> {
    let input = input.strip_prefix('\u{feff}').unwrap_or(input);
    let mut records = Vec::new();
    let mut record = Vec::new();
    let mut field = String::new();
    let mut chars = input.chars().peekable();
    let mut quoted = false;
    let mut field_started = false;

    while let Some(ch) = chars.next() {
        if quoted {
            match ch {
                '"' => {
                    if chars.peek() == Some(&'"') {
                        let _ = chars.next();
                        field.push('"');
                    } else {
                        quoted = false;
                    }
                }
                other => field.push(other),
            }
            continue;
        }
        match ch {
            '"' if !field_started => {
                quoted = true;
                field_started = true;
            }
            ',' => {
                record.push(std::mem::take(&mut field));
                field_started = false;
            }
            '\r' if chars.peek() == Some(&'\n') => {
                let _ = chars.next();
                finish_record(&mut records, &mut record, &mut field);
                field_started = false;
            }
            '\n' => {
                finish_record(&mut records, &mut record, &mut field);
                field_started = false;
            }
            other => {
                field.push(other);
                field_started = true;
            }
        }
    }

    if quoted {
        return Err(Error::Validation {
            field: "csv".to_string(),
            message: "unterminated quoted field".to_string(),
        });
    }
    if !field.is_empty() || !record.is_empty() {
        finish_record(&mut records, &mut record, &mut field);
    }
    Ok(records)
}

fn finish_record(records: &mut Vec<Vec<String>>, record: &mut Vec<String>, field: &mut String) {
    record.push(std::mem::take(field));
    records.push(std::mem::take(record));
}

#[cfg(test)]
mod tests {
    use super::{escape_field, neutralize_formula, parse, restore_formula, write_row};

    #[test]
    fn escapes_only_when_needed() {
        assert_eq!(escape_field("simple"), "simple");
        assert_eq!(escape_field("a,b"), "\"a,b\"");
        assert_eq!(escape_field("say \"hi\""), "\"say \"\"hi\"\"\"");
        assert_eq!(escape_field("two\nlines"), "\"two\nlines\"");
    }

    #[test]
    fn round_trips_quoted_fields() {
        let row = write_row(&["id", "a,b", "say \"hi\"", "line\nbreak"]);
        let parsed = parse(&row).unwrap_or_default();
        assert_eq!(
            parsed,
            vec![vec![
                "id".to_string(),
                "a,b".to_string(),
                "say \"hi\"".to_string(),
                "line\nbreak".to_string()
            ]]
        );
    }

    #[test]
    fn parses_crlf_bom_and_trailing_newline() {
        let parsed = parse("\u{feff}a,b\r\n1,2\r\n").unwrap_or_default();
        assert_eq!(
            parsed,
            vec![
                vec!["a".to_string(), "b".to_string()],
                vec!["1".to_string(), "2".to_string()]
            ]
        );
    }

    #[test]
    fn formula_guard_round_trips() {
        for value in [
            "=SUM(A1)", "+1", "- bugfix", "@user", "normal", "'texto", "",
        ] {
            assert_eq!(restore_formula(&neutralize_formula(value)), value);
        }
    }

    #[test]
    fn restores_only_the_exported_prefix() {
        assert_eq!(restore_formula("'=x"), "=x");
        assert_eq!(restore_formula("'texto"), "'texto");
        assert_eq!(restore_formula("texto"), "texto");
        assert_eq!(restore_formula("''=x"), "''=x");
    }

    #[test]
    fn rejects_unterminated_quote() {
        assert!(parse("a,\"b").is_err());
    }
}
