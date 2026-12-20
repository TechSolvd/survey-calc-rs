use std::f64::consts::PI;

/// Represents the sign of an angular value.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AngleSign {
    /// A positive or unsigned angular value.
    Positive,

    /// A negative angle value.
    Negative,
}

///The sign is stored separately to preserve negative angles
///whose whole-degree component is zero.
///
///Minutes must be between 0 and 59.
///Seconds must be finite and greater than or eqal to zero,
///but less than 60.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Dms {
    /// Sign of the entire angular value.
    pub sign: AngleSign,

    /// Whole degrees.
    pub degrees: u32,

    /// Whole arcminutes.
    pub minutes: u8,

    /// Arcsecons, including fractional seconds.
    pub seconds: f64,
}

/// Errors that may occur during angular conversions.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AngleError {
    /// The minute component is outside the valid range,
    InvalidMinutes,

    /// The second component is outside the valid range
    /// or is not a finite number.
    InvalidSeconds,

    /// The input or calculated angular value is not finite.
    NonFiniteAngle,

    /// The whole-degree component exceeds the supported range.
    DegreesOutOfRange,
}

/// Converts an angle from degrees, minutes, and seconds
/// to decimal degrees.
///
/// The conversion uses the following relationship:
///
/// DD = D + M / 60 + S / 3600
///
/// The sign is applied to the entire resulting angle.
///
/// # Arguments
///
/// * `dms` - The angle represented in DMS format.
///
/// # Returns
///
/// The equivalent angle in decimal degrees.
///
/// # Errors
///
/// Returns `AngleError::InvalidMinutes` if minutes exceed 59.
///
/// Returns `AngleError::InvalidSeconds` if seconds are
/// outside the interval [0, 60) or are not finite.
///
/// # Examples
///
/// ```
/// use survey_core::conversions::angles::{
///     dms_to_decimal, AngleSign, Dms
/// };
///
/// let angle = Dms {
///     sign: AngleSign::Positive,
///     degrees: 45,
///     minutes: 30,
///     seconds: 0.0,
/// };
///
/// let decimal = dms_to_decimal(angle).unwrap();
///
/// assert!((decimal - 45.5).abs() < 1e-12);
/// ```
pub fn dms_to_decimal(dms: Dms) -> Result<f64, AngleError> {
    // Validate the minute component.
    if dms.minutes >= 60 {
        return Err(AngleError::InvalidMinutes);
    }

    // Validate the second component.
    // This also rejects NaN and infinity.
    if !(0.0..60.0).contains(&dms.seconds) {
        return Err(AngleError::InvalidSeconds);
    }

    // Convert the individual components to decimal degrees.
    let degrees = f64::from(dms.degrees);
    let minutes = f64::from(dms.minutes) / 60.0;
    let seconds = dms.seconds / 3600.0;

    let decimal = degrees + minutes + seconds;

    // Apply the sign to the entire angle.
    let signed_decimal = match dms.sign {
        AngleSign::Positive => decimal,
        AngleSign::Negative => -decimal,
    };

    Ok(signed_decimal)
}

/// Converts an angle from decimal degrees to degrees,
/// minutes, and seconds.
///
/// The sign is preserved separately from the magnitude so
/// that negative angles smaller than one degree are retained.
///
/// The resulting seconds are not rounded. Presentation-level
/// rounding should be performed separately.
///
/// # Arguments
///
/// * `decimal` - The angular value in decimal degrees.
///
/// # Returns
///
/// The equivalent angle represented as a `Dms` structure.
///
/// # Errors
///
/// Returns `AngleError::NonFiniteAngle` if the input is
/// NaN or infinite.
///
/// Returns `AngleError::DegreesOutOfRange` if the whole-degree
/// component cannot be represented by a `u32`.
///
/// # Examples
///
/// ```
/// use survey_core::conversions::angles::{
///     decimal_to_dms, AngleSign
/// };
///
/// let angle = decimal_to_dms(45.5).unwrap();
///
/// assert_eq!(angle.sign, AngleSign::Positive);
/// assert_eq!(angle.degrees, 45);
/// assert_eq!(angle.minutes, 30);
/// assert!(angle.seconds.abs() < 1e-12);
/// ```
pub fn decimal_to_dms(decimal: f64) -> Result<Dms, AngleError> {
    // Reject NaN and infinite values.
    if !decimal.is_finite() {
        return Err(AngleError::NonFiniteAngle);
    }

    // Preserve the original sign before extracting the magnitude.
    let sign = if decimal.is_sign_negative() {
        AngleSign::Negative
    } else {
        AngleSign::Positive
    };

    // Work with the positive magnitude of the agnle.
    let magnitude = decimal.abs();

    // Extract the whole-degree component.
    let degrees = magnitude.floor();

    //Ensure the falue fits into the selected integer type.
    if degrees > f64::from(u32::MAX) {
        return Err(AngleError::DegreesOutOfRange);
    }

    // Convert the fractional degrees into total arcminutes.
    let total_minutes = (magnitude - degrees) * 60.0;

    // Extract the whole-minute component.
    let minutes = total_minutes.floor();

    // Convert fractional minutes into arcseconds.
    let seconds = (total_minutes - minutes) * 60.0;

    // Construct and return the DMS angle.
    Ok(Dms {
        sign,
        degrees: degrees as u32,
        minutes: minutes as u8,
        seconds,
    })
}

/// Converts an angle from radians to decimal degrees.
///
/// # Arguments
///
/// * `radians` - The angular value in radians.
///
/// # Returns
///
/// The equivalent angular value in decimal degrees.
///
/// # Examples
///
/// ```
/// use survey_core::conversions::angles::radians_to_degrees;
///
/// let degrees = radians_to_degrees(std::f64::consts::PI);
/// assert!((degrees - 180.0).abs() < 1e-12);
/// ```
pub fn radians_to_degrees(radians: f64) -> f64 {
    radians.to_degrees()
}

/// Converts an angle from decimal degrees to radians.
///
/// # Arguments
///
/// * `degrees` - The angular value in decimal degrees.
///
/// # Returns
///
/// The equivalent angular value in radians.
///
/// # Examples
///
/// ```
/// use survey_core::conversions::angles::degrees_to_radians;
///
/// let radians = degrees_to_radians(180.0);
/// assert!((radians - std::f64::consts::PI).abs() < 1e-12);
/// ```
pub fn degrees_to_radians(degrees: f64) -> f64 {
    degrees.to_radians()
}

/// Supported angular units for scalar angle conversions.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AngleUnit {
    Degrees,
    Radians,
    Gradians,
    Arcminutes,
    Arcseconds,
}

/// Returns the number of radians represented by unit
/// of the specified angular measurement.
fn radians_per_unit(unit: AngleUnit) -> f64 {
    match unit {
        // For each enum varian, return its conversion factor.
        AngleUnit::Degrees => PI / 180.0,
        AngleUnit::Radians => 1.0,
        AngleUnit::Gradians => PI / 200.0,
        AngleUnit::Arcminutes => PI / 10800.0,
        AngleUnit::Arcseconds => PI / 648000.0,
    }
}

/// Converts an angular value between supported angular units.
///
/// Radians are used as the canonical intermediate unit.
/// The input value is first converted to radians and then
/// converted from radians to the requested output unit.
///
/// # Arguments
///
/// * `value` - The angular value to convert.
/// * `from` - The input angular unit.
/// * `to` - The requested output angular unit.
///
/// # Returns
///
/// The equivalent angular value in the requested unit.
///
/// # Errors
///
/// Returns `AngleError::NonFiniteAngle` if the input
/// or calculated result is not finite.
///
/// # Examples
///
/// ```
/// use survey_core::conversions::angles::{
///     convert_angle, AngleUnit
/// };
///
/// let result = convert_angle(
///     90.0,
///     AngleUnit::Degrees,
///     AngleUnit::Gradians,
/// ).unwrap();
///
/// assert!((result - 100.0).abs() < 1e-12);
/// ```
pub fn convert_angle(value: f64, from: AngleUnit, to: AngleUnit) -> Result<f64, AngleError> {
    // Reject NaN and infinite input values.
    if !value.is_finite() {
        return Err(AngleError::NonFiniteAngle);
    }

    // No conversion is required when the units are identical.
    if from == to {
        return Ok(value);
    }

    // Obtain the conversion factors for both angular units.
    let input_factor = radians_per_unit(from);
    let output_factor = radians_per_unit(to);

    // Convert the input value to radians.
    let radians = value * input_factor;

    // Convert radians to the requested output unit.
    let result = radians / output_factor;

    // Reject a non-finite result caused by numerical overflow.
    if !result.is_finite() {
        return Err(AngleError::NonFiniteAngle);
    }

    Ok(result)
}
