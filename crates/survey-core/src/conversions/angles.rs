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

