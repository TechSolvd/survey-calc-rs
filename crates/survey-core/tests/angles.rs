//! Tests for angular unit conversions.

use std::f64::consts::PI;
use survey_core::conversions::angles::*;

const TOLERANCE: f64 = 1e-12;

#[test]
fn degrees_to_radians_zero() {
    let result = degrees_to_radians(0.0);

    assert!(result.abs() < TOLERANCE);
}

#[test]
fn degrees_to_radians_right_angle() {
    let result = degrees_to_radians(90.0);
    let expected = PI / 2.0;

    assert!((result - expected).abs() < TOLERANCE);
}

#[test]
fn degrees_to_radians_straight_angle() {
    let result = degrees_to_radians(180.0);

    assert!((result - PI).abs() < TOLERANCE);
}

#[test]
fn degrees_to_radians_negative_angle() {
    let result = degrees_to_radians(-90.0);
    let expected = -PI / 2.0;

    assert!((result - expected).abs() < TOLERANCE);
}

#[test]
fn radians_to_degrees_zero() {
    let result = radians_to_degrees(0.0);

    assert!(result.abs() < TOLERANCE);
}

#[test]
fn radians_to_degrees_right_angle() {
    let result = radians_to_degrees(PI / 2.0);

    assert!((result - 90.0).abs() < TOLERANCE);
}

#[test]
fn radians_to_degrees_straight_angle() {
    let result = radians_to_degrees(PI);

    assert!((result - 180.0).abs() < TOLERANCE);
}

#[test]
fn radians_to_degrees_negative_angle() {
    let result = radians_to_degrees(-PI / 2.0);

    assert!((result - (-90.0)).abs() < TOLERANCE);
}

#[test]
fn angle_conversion_round_trip() {
    let original = 123.456;
    let radians = degrees_to_radians(original);
    let converted = radians_to_degrees(radians);

    assert!((converted - original).abs() < TOLERANCE);
}

#[test]
fn dms_to_decimal_positive() {
    let angle = Dms {
        sign: AngleSign::Positive,
        degrees: 45,
        minutes: 30,
        seconds: 15.0,
    };

    let result = dms_to_decimal(angle).unwrap();
    let expected = 45.50416666666667;

    assert!((result - expected).abs() < TOLERANCE);
}

#[test]
fn dms_to_decimal_negative() {
    let angle = Dms {
        sign: AngleSign::Negative,
        degrees: 45,
        minutes: 30,
        seconds: 0.0,
    };

    let result = dms_to_decimal(angle).unwrap();

    assert!((result - (-45.5)).abs() < TOLERANCE);
}

#[test]
fn dms_to_decimal_negative_subdegree() {
    let angle = Dms {
        sign: AngleSign::Negative,
        degrees: 0,
        minutes: 30,
        seconds: 0.0,
    };

    let result = dms_to_decimal(angle).unwrap();

    assert!((result - (-0.5)).abs() < TOLERANCE);
}

#[test]
fn decimal_to_dms_positive() {
    let result = decimal_to_dms(45.5).unwrap();

    assert_eq!(result.sign, AngleSign::Positive);
    assert_eq!(result.degrees, 45);
    assert_eq!(result.minutes, 30);
    assert!(result.seconds.abs() < TOLERANCE);
}

#[test]
fn decimal_to_dms_negative_subdegree() {
    let result = decimal_to_dms(-0.5).unwrap();

    assert_eq!(result.sign, AngleSign::Negative);
    assert_eq!(result.degrees, 0);
    assert_eq!(result.minutes, 30);
    assert!(result.seconds.abs() < TOLERANCE);
}

#[test]
fn decimal_to_dms_fractional_seconds() {
    let result = decimal_to_dms(12.125).unwrap();

    assert_eq!(result.degrees, 12);
    assert_eq!(result.minutes, 7);
    assert!((result.seconds - 30.0).abs() < TOLERANCE);
}

#[test]
fn dms_rejects_invalid_minutes() {
    let angle = Dms {
        sign: AngleSign::Positive,
        degrees: 45,
        minutes: 60,
        seconds: 0.0,
    };

    assert_eq!(dms_to_decimal(angle), Err(AngleError::InvalidMinutes));
}

#[test]
fn dms_rejects_invalid_seconds() {
    let angle = Dms {
        sign: AngleSign::Positive,
        degrees: 45,
        minutes: 30,
        seconds: 60.0,
    };

    assert_eq!(dms_to_decimal(angle), Err(AngleError::InvalidSeconds));
}

#[test]
fn dms_rejects_nan_seconds() {
    let angle = Dms {
        sign: AngleSign::Positive,
        degrees: 45,
        minutes: 30,
        seconds: f64::NAN,
    };

    assert_eq!(dms_to_decimal(angle), Err(AngleError::InvalidSeconds));
}

#[test]
fn decimal_to_dms_rejects_nonfinite_angles() {
    assert_eq!(decimal_to_dms(f64::NAN), Err(AngleError::NonFiniteAngle));

    assert_eq!(
        decimal_to_dms(f64::INFINITY),
        Err(AngleError::NonFiniteAngle)
    );
}

#[test]
fn decimal_to_dms_rejects_out_of_range_degrees() {
    let decimal = f64::from(u32::MAX) + 1.0;

    assert_eq!(decimal_to_dms(decimal), Err(AngleError::DegreesOutOfRange));
}

#[test]
fn dms_conversion_round_trip() {
    let original = -123.456789;

    let dms = decimal_to_dms(original).unwrap();
    let converted = dms_to_decimal(dms).unwrap();

    assert!((original - converted).abs() < TOLERANCE);
}

// conver_angle function tests
#[test]
fn convert_degrees_to_radians() {
    let result = convert_angle(180.0, AngleUnit::Degrees, AngleUnit::Radians).unwrap();

    assert!((result - PI).abs() < TOLERANCE);
}

#[test]
fn convert_gradians_to_degrees() {
    let result = convert_angle(100.0, AngleUnit::Gradians, AngleUnit::Degrees).unwrap();

    assert!((result - 90.0).abs() < TOLERANCE);
}

#[test]
fn convert_degrees_to_arcseconds() {
    let result = convert_angle(1.0, AngleUnit::Degrees, AngleUnit::Arcseconds).unwrap();

    assert!((result - 3600.0).abs() < TOLERANCE);
}

#[test]
fn convert_identical_angular_units() {
    let result = convert_angle(45.5, AngleUnit::Degrees, AngleUnit::Degrees).unwrap();

    assert_eq!(result, 45.5);
}

#[test]
fn convert_angle_rejects_nonfinite_input() {
    let result = convert_angle(f64::NAN, AngleUnit::Degrees, AngleUnit::Radians);

    assert_eq!(result, Err(AngleError::NonFiniteAngle));
}

#[test]
fn convert_angle_rejects_overflow() {
    let result = convert_angle(f64::MAX, AngleUnit::Radians, AngleUnit::Arcseconds);

    assert_eq!(result, Err(AngleError::NonFiniteAngle));
}
