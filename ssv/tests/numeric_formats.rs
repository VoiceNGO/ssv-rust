/// Tests for all numeric format features:
///   - Radix literals (0b, 0o, 0x)
///   - Exponential notation (1e3, 2.5e-4)
///   - DISABLE_BINARY_NUMBERS / DISABLE_OCTAL_NUMBERS / DISABLE_HEX_NUMBERS / DISABLE_RADIX_NUMBERS
///   - DISABLE_EXPONENTIAL_NUMBERS
///   - DECIMAL_SEPARATOR
///   - NUMERIC_SEPARATOR
///   - PARENTHETICAL_NEGATIVES
use ssv::{from_str, Error, FromRow, ToRow};

// ── single-field row structs ──────────────────────────────────────────────────

#[derive(Debug, PartialEq, FromRow, ToRow)]
struct IntRow {
    n: i64,
}

#[derive(Debug, PartialEq, FromRow, ToRow)]
struct UIntRow {
    n: u64,
}

#[derive(Debug, PartialEq, FromRow, ToRow)]
struct FloatRow {
    n: f64,
}

// ── helpers ───────────────────────────────────────────────────────────────────

fn parse_int(header_type: &str, value: &str) -> Result<i64, Error> {
    let src = format!("n:{}\n{}", header_type, value);
    let (rows, _): (Vec<IntRow>, _) = from_str(&src).map(|t| t.into_first())?;
    Ok(rows[0].n)
}

fn parse_uint(header_type: &str, value: &str) -> Result<u64, Error> {
    let src = format!("n:{}\n{}", header_type, value);
    let (rows, _): (Vec<UIntRow>, _) = from_str(&src).map(|t| t.into_first())?;
    Ok(rows[0].n)
}

fn parse_float(header_type: &str, value: &str) -> Result<f64, Error> {
    let src = format!("n:{}\n{}", header_type, value);
    let (rows, _): (Vec<FloatRow>, _) = from_str(&src).map(|t| t.into_first())?;
    Ok(rows[0].n)
}

fn with_directive_int(directive: &str, header_type: &str, value: &str) -> Result<i64, Error> {
    let src = format!("#! {}\nn:{}\n{}", directive, header_type, value);
    let (rows, _): (Vec<IntRow>, _) = from_str(&src).map(|t| t.into_first())?;
    Ok(rows[0].n)
}

fn directive_int_err(directive: &str, header_type: &str, value: &str) -> Error {
    let src = format!("#! {}\nn:{}\n{}", directive, header_type, value);
    from_str::<IntRow>(&src).unwrap_err()
}

// ── radix literals ────────────────────────────────────────────────────────────

#[test]
fn hex_literal() {
    assert_eq!(parse_int("int64", "0xFF").unwrap(), 255);
    assert_eq!(parse_int("int64", "0x1F").unwrap(), 31);
    assert_eq!(parse_int("int64", "0xDEADBEEF").unwrap(), 0xDEAD_BEEF);
}

#[test]
fn hex_case_insensitive() {
    assert_eq!(parse_int("int64", "0xff").unwrap(), 255);
    assert_eq!(parse_int("int64", "0XFF").unwrap(), 255);
    assert_eq!(parse_int("int64", "0Xff").unwrap(), 255);
}

#[test]
fn hex_negative() {
    assert_eq!(parse_int("int64", "-0x10").unwrap(), -16);
}

#[test]
fn octal_literal() {
    assert_eq!(parse_int("int64", "0o17").unwrap(), 15);
    assert_eq!(parse_int("int64", "0O777").unwrap(), 511);
}

#[test]
fn octal_negative() {
    assert_eq!(parse_int("int64", "-0o10").unwrap(), -8);
}

#[test]
fn binary_literal() {
    assert_eq!(parse_int("int64", "0b1010").unwrap(), 10);
    assert_eq!(parse_int("int64", "0B1111").unwrap(), 15);
}

#[test]
fn binary_negative() {
    assert_eq!(parse_int("int64", "-0b100").unwrap(), -4);
}

#[test]
fn radix_for_unsigned() {
    assert_eq!(parse_uint("uint64", "0xFF").unwrap(), 255);
    assert_eq!(parse_uint("uint64", "0b1111").unwrap(), 15);
    assert_eq!(parse_uint("uint64", "0o777").unwrap(), 511);
}

#[test]
fn radix_invalid_digits() {
    parse_int("int64", "0b102").unwrap_err();
    parse_int("int64", "0o89").unwrap_err();
}

// ── exponential notation ──────────────────────────────────────────────────────

#[test]
fn exponential_int() {
    assert_eq!(parse_int("int64", "1e3").unwrap(), 1000);
    assert_eq!(parse_int("int64", "2E6").unwrap(), 2_000_000);
}

#[test]
fn exponential_float() {
    assert!((parse_float("float64", "1.5e2").unwrap() - 150.0).abs() < 1e-9);
    assert!((parse_float("float64", "2.5e-1").unwrap() - 0.25).abs() < 1e-9);
}

#[test]
fn exponential_whole_number_ok() {
    // 1.5e1 = 15 — valid integer
    assert_eq!(parse_int("int64", "1.5e1").unwrap(), 15);
}

#[test]
fn exponential_non_whole_int_fails() {
    // 1.5e0 = 1.5 — not a whole number
    parse_int("int64", "1.5e0").unwrap_err();
}

#[test]
fn exponential_unsigned() {
    assert_eq!(parse_uint("uint64", "1e3").unwrap(), 1000);
}

// ── DISABLE_BINARY_NUMBERS ────────────────────────────────────────────────────

#[test]
fn disable_binary_rejects_0b() {
    let e = directive_int_err("DISABLE_BINARY_NUMBERS", "int64", "0b1010");
    assert!(matches!(e, Error::ConversionError { .. }));
}

#[test]
fn disable_binary_allows_hex() {
    assert_eq!(with_directive_int("DISABLE_BINARY_NUMBERS", "int64", "0xFF").unwrap(), 255);
}

// ── DISABLE_OCTAL_NUMBERS ─────────────────────────────────────────────────────

#[test]
fn disable_octal_rejects_0o() {
    let e = directive_int_err("DISABLE_OCTAL_NUMBERS", "int64", "0o17");
    assert!(matches!(e, Error::ConversionError { .. }));
}

#[test]
fn disable_octal_allows_hex() {
    assert_eq!(with_directive_int("DISABLE_OCTAL_NUMBERS", "int64", "0xFF").unwrap(), 255);
}

// ── DISABLE_HEX_NUMBERS ───────────────────────────────────────────────────────

#[test]
fn disable_hex_rejects_0x() {
    let e = directive_int_err("DISABLE_HEX_NUMBERS", "int64", "0xFF");
    assert!(matches!(e, Error::ConversionError { .. }));
}

#[test]
fn disable_hex_allows_binary() {
    assert_eq!(with_directive_int("DISABLE_HEX_NUMBERS", "int64", "0b101").unwrap(), 5);
}

// ── DISABLE_RADIX_NUMBERS ─────────────────────────────────────────────────────

#[test]
fn disable_radix_rejects_all() {
    for val in &["0b101", "0o17", "0xFF"] {
        let e = directive_int_err("DISABLE_RADIX_NUMBERS", "int64", val);
        assert!(matches!(e, Error::ConversionError { .. }), "expected error for {}", val);
    }
}

#[test]
fn disable_radix_allows_decimal() {
    assert_eq!(with_directive_int("DISABLE_RADIX_NUMBERS", "int64", "42").unwrap(), 42);
}

// ── DISABLE_* 0 (turn off) ───────────────────────────────────────────────────

#[test]
fn disable_binary_zero_re_enables_binary() {
    // Disable then re-enable — binary should parse fine.
    let src = "#! DISABLE_BINARY_NUMBERS\n#! DISABLE_BINARY_NUMBERS 0\nn:int64\n0b101";
    let (rows, _): (Vec<IntRow>, _) = from_str(src).unwrap().into_first();
    assert_eq!(rows[0].n, 5);
}

#[test]
fn disable_octal_zero_re_enables_octal() {
    let src = "#! DISABLE_OCTAL_NUMBERS\n#! DISABLE_OCTAL_NUMBERS 0\nn:int64\n0o17";
    let (rows, _): (Vec<IntRow>, _) = from_str(src).unwrap().into_first();
    assert_eq!(rows[0].n, 15);
}

#[test]
fn disable_hex_zero_re_enables_hex() {
    let src = "#! DISABLE_HEX_NUMBERS\n#! DISABLE_HEX_NUMBERS 0\nn:int64\n0xFF";
    let (rows, _): (Vec<IntRow>, _) = from_str(src).unwrap().into_first();
    assert_eq!(rows[0].n, 255);
}

#[test]
fn disable_radix_zero_re_enables_all_radix() {
    // DISABLE_RADIX_NUMBERS 0 should re-enable binary, octal, and hex.
    for (val, expected) in &[("0b10", 2i64), ("0o10", 8), ("0x10", 16)] {
        let src = format!("#! DISABLE_RADIX_NUMBERS\n#! DISABLE_RADIX_NUMBERS 0\nn:int64\n{}", val);
        let (rows, _): (Vec<IntRow>, _) = from_str(&src).unwrap().into_first();
        assert_eq!(rows[0].n, *expected, "failed for {}", val);
    }
}

#[test]
fn disable_exponential_zero_re_enables_exp() {
    let src = "#! DISABLE_EXPONENTIAL_NUMBERS\n#! DISABLE_EXPONENTIAL_NUMBERS 0\nn:int64\n1e3";
    let (rows, _): (Vec<IntRow>, _) = from_str(src).unwrap().into_first();
    assert_eq!(rows[0].n, 1000);
}

// ── DISABLE_EXPONENTIAL_NUMBERS ───────────────────────────────────────────────

#[test]
fn disable_exponential_rejects_int_exp() {
    let e = directive_int_err("DISABLE_EXPONENTIAL_NUMBERS", "int64", "1e3");
    assert!(matches!(e, Error::ConversionError { .. }));
}

#[test]
fn disable_exponential_rejects_float_exp() {
    let src = "#! DISABLE_EXPONENTIAL_NUMBERS\nn:float64\n1.5e2";
    from_str::<FloatRow>(src).unwrap_err();
}

#[test]
fn disable_exponential_allows_plain_float() {
    let src = "#! DISABLE_EXPONENTIAL_NUMBERS\nn:float64\n3.14";
    let (rows, _): (Vec<FloatRow>, _) = from_str(src).unwrap().into_first();
    assert!((rows[0].n - 3.14).abs() < 1e-9);
}

// ── DECIMAL_SEPARATOR ─────────────────────────────────────────────────────────

#[test]
fn decimal_separator_comma() {
    let src = "#! DECIMAL_SEPARATOR ,\nn:float64\n3,14";
    let (rows, _): (Vec<FloatRow>, _) = from_str(src).unwrap().into_first();
    assert!((rows[0].n - 3.14).abs() < 1e-9);
}

#[test]
fn decimal_separator_default_dot() {
    assert!((parse_float("float64", "3.14").unwrap() - 3.14).abs() < 1e-9);
}

#[test]
fn decimal_separator_comma_with_exp() {
    // 1,5e2 with decimal_separator=',' → 1.5e2 = 150.0
    let src = "#! DECIMAL_SEPARATOR ,\nn:float64\n1,5e2";
    let (rows, _): (Vec<FloatRow>, _) = from_str(src).unwrap().into_first();
    assert!((rows[0].n - 150.0).abs() < 1e-9);
}

// ── NUMERIC_SEPARATOR ─────────────────────────────────────────────────────────

#[test]
fn numeric_separator_int() {
    let src = "#! NUMERIC_SEPARATOR _\nn:int64\n1_000_000";
    let (rows, _): (Vec<IntRow>, _) = from_str(src).unwrap().into_first();
    assert_eq!(rows[0].n, 1_000_000);
}

#[test]
fn numeric_separator_float() {
    let src = "#! NUMERIC_SEPARATOR _\nn:float64\n1_000.5";
    let (rows, _): (Vec<FloatRow>, _) = from_str(src).unwrap().into_first();
    assert!((rows[0].n - 1000.5).abs() < 1e-9);
}

#[test]
fn numeric_separator_with_hex() {
    let src = "#! NUMERIC_SEPARATOR _\nn:int64\n0xFF_FF";
    let (rows, _): (Vec<IntRow>, _) = from_str(src).unwrap().into_first();
    assert_eq!(rows[0].n, 0xFFFF);
}

// ── PARENTHETICAL_NEGATIVES ───────────────────────────────────────────────────

#[test]
fn parenthetical_negatives_int() {
    let src = "#! PARENTHETICAL_NEGATIVES\nn:int64\n(42)";
    let (rows, _): (Vec<IntRow>, _) = from_str(src).unwrap().into_first();
    assert_eq!(rows[0].n, -42);
}

#[test]
fn parenthetical_negatives_float() {
    let src = "#! PARENTHETICAL_NEGATIVES\nn:float64\n(3.14)";
    let (rows, _): (Vec<FloatRow>, _) = from_str(src).unwrap().into_first();
    assert!((rows[0].n - (-3.14)).abs() < 1e-9);
}

#[test]
fn parenthetical_negatives_zero() {
    let src = "#! PARENTHETICAL_NEGATIVES\nn:int64\n(0)";
    let (rows, _): (Vec<IntRow>, _) = from_str(src).unwrap().into_first();
    assert_eq!(rows[0].n, 0);
}

#[test]
fn parenthetical_negatives_uint_fails() {
    let src = "#! PARENTHETICAL_NEGATIVES\nn:uint64\n(500)";
    from_str::<UIntRow>(src).unwrap_err();
}

#[test]
fn without_parenthetical_negatives_parens_fail() {
    let src = "n:int64\n(42)";
    from_str::<IntRow>(src).unwrap_err();
}

// ── combined ──────────────────────────────────────────────────────────────────

#[test]
fn numeric_separator_and_hex() {
    let src = "#! NUMERIC_SEPARATOR _\nn:uint64\n0x_FF_FF";
    let (rows, _): (Vec<UIntRow>, _) = from_str(src).unwrap().into_first();
    assert_eq!(rows[0].n, 0xFFFF);
}

#[test]
fn decimal_sep_and_numeric_sep_together() {
    let src = "#! DECIMAL_SEPARATOR ,\n#! NUMERIC_SEPARATOR _\nn:float64\n1_234,56";
    let (rows, _): (Vec<FloatRow>, _) = from_str(src).unwrap().into_first();
    assert!((rows[0].n - 1234.56).abs() < 1e-6);
}

#[test]
fn parenthetical_and_radix() {
    // (0xFF) → -255
    let src = "#! PARENTHETICAL_NEGATIVES\nn:int64\n(0xFF)";
    let (rows, _): (Vec<IntRow>, _) = from_str(src).unwrap().into_first();
    assert_eq!(rows[0].n, -255);
}
