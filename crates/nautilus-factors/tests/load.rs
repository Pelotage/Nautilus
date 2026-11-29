//! Factorset loading tests.

use nautilus_factors::{FactorError, Factorset, parse_csv, parse_f64, sha256_hex};
use std::path::{Path, PathBuf};

fn fixture() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/demo/1")
}

#[test]
fn sha256_known_vector() {
    // Validates sha256_hex. Oracle: FIPS 180-2 appendix B.1 example, "abc".
    assert_eq!(
        sha256_hex(b"abc"),
        "sha256:ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
    );
}

#[test]
fn loads_fixture() {
    // Validates load: rows, trimmed fields, empty field, comment skipping, meta,
    // and digest = sha256 of manifest bytes. Oracle: values written by hand in the fixture.
    let fs = Factorset::load(&fixture()).unwrap();
    let t = fs.table("factors.csv").unwrap();
    assert_eq!(t.header, ["key", "value"]);
    assert_eq!(t.rows.len(), 3);
    assert_eq!(t.rows[1], ["b", "2.0"]);
    assert_eq!(t.rows[2][1], "");
    let v = t.column("value").unwrap();
    assert_eq!(parse_f64(t, 0, v, "factors.csv").unwrap(), 1.5);
    assert_eq!(fs.meta("unit").unwrap(), "gCO2e/t-km");
    assert!(matches!(fs.meta("nope"), Err(FactorError::MissingMeta(_))));
    let bytes = std::fs::read(fixture().join("manifest.toml")).unwrap();
    assert_eq!(fs.digest, sha256_hex(&bytes));
    assert_eq!(fs.factor_ref().source, "demo");
    assert_eq!(fs.factor_ref().digest, fs.digest);
}

#[test]
fn tampered_file_is_rejected() {
    // Validates digest verification. Oracle: appending one byte to a copy must give
    // DigestMismatch naming factors.csv with the manifest digest as expected.
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join("factors-tamper");
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    for f in ["manifest.toml", "factors.csv"] {
        std::fs::copy(fixture().join(f), dir.join(f)).unwrap();
    }
    let mut csv = std::fs::read(dir.join("factors.csv")).unwrap();
    csv.push(b'\n');
    std::fs::write(dir.join("factors.csv"), csv).unwrap();
    match Factorset::load(&dir) {
        Err(FactorError::DigestMismatch {
            file,
            expected,
            actual,
        }) => {
            assert_eq!(file, "factors.csv");
            assert_ne!(expected, actual);
        }
        other => panic!("expected DigestMismatch, got {other:?}"),
    }
}

#[test]
fn pin_mismatch_is_rejected() {
    // Validates pinning. Oracle: the true digest passes, a wrong one gives PinMismatch.
    let good = Factorset::load(&fixture()).unwrap().digest;
    assert!(Factorset::load_pinned(&fixture(), &good).is_ok());
    let err = Factorset::load_pinned(&fixture(), "sha256:00").unwrap_err();
    assert_eq!(
        err,
        FactorError::PinMismatch {
            expected: "sha256:00".into(),
            actual: good
        }
    );
}

#[test]
fn quoted_csv_rejected() {
    // Validates quote rejection. Oracle: quote on line 2 -> UnsupportedCsv line 2.
    let err = parse_csv("a,b\n\"x\",1\n", "t.csv").unwrap_err();
    assert_eq!(
        err,
        FactorError::UnsupportedCsv {
            file: "t.csv".into(),
            line: 2
        }
    );
}

#[test]
fn ragged_row_rejected() {
    // Validates field-count check. Oracle: 3 fields under a 2-column header on line 3.
    let err = parse_csv("a,b\n1,2\n1,2,3\n", "t.csv").unwrap_err();
    assert_eq!(
        err,
        FactorError::RaggedRow {
            file: "t.csv".into(),
            line: 3
        }
    );
}

#[test]
fn missing_column_named() {
    // Validates column lookup error. Oracle: Display text contains the requested name and the file name.
    let t = parse_csv("a,b\n1,2\n", "factors.csv").unwrap();
    assert_eq!(t.column("b").unwrap(), 1);
    let msg = t.column("zzz").unwrap_err().to_string();
    assert!(msg.contains("zzz") && msg.contains("factors.csv"));
}

#[test]
fn parse_f64_rejects_empty_and_nan() {
    // Validates finite-only parsing. Oracle: "", "NaN", "inf" fail with BadNumber; "1e3" is 1000.
    let t = parse_csv("v\n\nNaN\ninf\n1e3\n", "t.csv").unwrap();
    assert_eq!(t.rows.len(), 3);
    for r in 0..2 {
        assert!(matches!(
            parse_f64(&t, r, 0, "t.csv"),
            Err(FactorError::BadNumber { .. })
        ));
    }
    let t2 = parse_csv("v,w\n,1\n1e3,2\n", "t.csv").unwrap();
    assert!(matches!(
        parse_f64(&t2, 0, 0, "t.csv"),
        Err(FactorError::BadNumber { .. })
    ));
    assert_eq!(parse_f64(&t2, 1, 0, "t.csv").unwrap(), 1000.0);
}
