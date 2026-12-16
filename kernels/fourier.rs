use std::f64::consts::PI;

fn coefficient(k: u32, waveform: u32) -> f64 {
    let n = f64::from(2 * k + 1);
    if waveform == 0 {
        4.0 / (PI * n)
    } else {
        let sign = if k.is_multiple_of(2) { 1.0 } else { -1.0 };
        sign * 8.0 / (PI * PI * n * n)
    }
}

#[unsafe(no_mangle)]
pub extern "C" fn sample(x: f64, terms: u32, waveform: u32) -> f64 {
    if !x.is_finite() || !(1..=64).contains(&terms) || waveform > 1 {
        return f64::NAN;
    }
    (0..terms)
        .map(|k| coefficient(k, waveform) * (f64::from(2 * k + 1) * x).sin())
        .sum()
}

#[unsafe(no_mangle)]
pub extern "C" fn rms_error(terms: u32, waveform: u32) -> f64 {
    if !(1..=64).contains(&terms) || waveform > 1 {
        return f64::NAN;
    }
    let total_energy = if waveform == 0 { 1.0 } else { 1.0 / 3.0 };
    let included_energy = (0..terms)
        .map(|k| coefficient(k, waveform).powi(2) / 2.0)
        .sum::<f64>();
    (total_energy - included_energy).max(0.0).sqrt()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn square_wave() {
        assert_eq!(sample(0.0, 64, 0), 0.0);
        assert!((sample(PI / 2.0, 1, 0) - 4.0 / PI).abs() < 1e-12);
        assert!((sample(-PI / 2.0, 64, 0) + 1.0).abs() < 0.01);
        assert!(sample(1.0, 65, 0).is_nan());
    }

    #[test]
    fn triangle_converges_faster() {
        assert!((sample(PI / 2.0, 64, 1) - 1.0).abs() < 0.004);
        assert!(rms_error(8, 1) < rms_error(8, 0));
        assert!(rms_error(64, 0) < rms_error(8, 0));
        assert!(rms_error(1, 2).is_nan());
    }
}
