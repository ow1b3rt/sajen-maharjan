const VERTICES: [[f64; 3]; 8] = [
    [-1., -1., -1.],
    [1., -1., -1.],
    [1., 1., -1.],
    [-1., 1., -1.],
    [-1., -1., 1.],
    [1., -1., 1.],
    [1., 1., 1.],
    [-1., 1., 1.],
];

#[unsafe(no_mangle)]
pub extern "C" fn project(
    vertex: u32,
    axis: u32,
    yaw: f64,
    pitch: f64,
    distance: f64,
    mode: u32,
) -> f64 {
    let Some([x, y, z]) = VERTICES.get(vertex as usize).copied() else {
        return f64::NAN;
    };
    if !yaw.is_finite()
        || !pitch.is_finite()
        || !(3.0..=12.0).contains(&distance)
        || axis > 2
        || mode > 1
    {
        return f64::NAN;
    }
    let (ys, yc) = yaw.to_radians().sin_cos();
    let (ps, pc) = pitch.to_radians().sin_cos();
    let rotated_x = yc * x + ys * z;
    let rotated_z = yc * z - ys * x;
    let rotated_y = pc * y - ps * rotated_z;
    let depth = ps * y + pc * rotated_z + distance;
    let divisor = if mode == 0 { depth } else { 4.5 };
    match axis {
        0 => rotated_x / divisor,
        1 => rotated_y / divisor,
        _ => depth,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn projection_and_depth() {
        assert_eq!(project(0, 0, 0., 0., 5., 0), -0.25);
        assert!((project(0, 0, 0., 0., 8., 0)).abs() < 0.25);
        assert_eq!(project(0, 0, 0., 0., 5., 1), project(0, 0, 0., 0., 8., 1));
        assert_eq!(project(0, 2, 0., 0., 5., 1), 4.0);
        assert!(project(9, 0, 0., 0., 3., 0).is_nan());
    }
}
