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
