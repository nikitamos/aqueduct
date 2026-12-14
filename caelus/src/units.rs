//! Parsing and validation of numeric parameters shown in the Parameters tab.
//!
//! Values are millimetres or line widths and must be finite and strictly
//! positive: a negative size or a `NaN` produces an invalid SVG/TeX document.

/// Parses a user-entered positive finite `f32`.
///
/// Leading and trailing whitespace is ignored so that copy-pasted values such
/// as `" 20 "` remain usable.
pub fn parse_unit_value(input: &str) -> Result<f32, String> {
    let value: f32 = input
        .trim()
        .parse()
        .map_err(|error: std::num::ParseFloatError| error.to_string())?;
    if !value.is_finite() {
        return Err("value must be finite".to_string());
    }
    if value <= 0.0 {
        return Err("value must be greater than zero".to_string());
    }
    Ok(value)
}

#[cfg(test)]
mod tests {
    use super::*;
    use rstest::rstest;

    #[rstest]
    #[case("20", 20.0)]
    #[case("0.4", 0.4)]
    #[case(" 12.5 ", 12.5)]
    #[case("1e2", 100.0)]
    fn parses_positive_finite_values(#[case] input: &str, #[case] expected: f32) {
        // Act
        let value = parse_unit_value(input);

        // Assert
        assert_eq!(value, Ok(expected));
    }

    #[rstest]
    #[case("")]
    #[case("abc")]
    #[case("1,5")]
    fn rejects_non_numeric_values(#[case] input: &str) {
        // Act
        let error = parse_unit_value(input).unwrap_err();

        // Assert
        assert!(!error.is_empty());
    }

    #[rstest]
    #[case("0")]
    #[case("-0.0")]
    #[case("-20")]
    #[case("NaN")]
    #[case("inf")]
    #[case("-inf")]
    fn rejects_non_positive_or_non_finite_values(#[case] input: &str) {
        // Act
        let error = parse_unit_value(input).unwrap_err();

        // Assert
        assert!(
            error.contains("finite") || error.contains("greater than zero"),
            "{input}: {error}"
        );
    }
}
