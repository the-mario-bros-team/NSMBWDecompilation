//! Row-major 3D affine transforms.

/// Three rows of a linear transform followed by its translation column.
/// The implicit fourth row is `[0, 0, 0, 1]`.
pub type Matrix3x4 = [[f32; 4]; 3];

/// Applies the linear transform and translation to a point.
#[inline]
pub fn transform_point(matrix: &Matrix3x4, point: [f32; 3]) -> [f32; 3] {
    std::array::from_fn(|r| linear_component(matrix[r], point) + matrix[r][3])
}

/// Applies the linear transform to a direction or displacement.
pub fn transform_vector(matrix: &Matrix3x4, vector: [f32; 3]) -> [f32; 3] {
    matrix.map(|row| linear_component(row, vector))
}

/// Combines two transforms, applying `inner` first and then `outer`.
pub fn compose(outer: &Matrix3x4, inner: &Matrix3x4) -> Matrix3x4 {
    outer.map(|row| {
        let component = |c| linear_component(row, [inner[0][c], inner[1][c], inner[2][c]]);
        [
            component(0),
            component(1),
            component(2),
            component(3) + row[3],
        ]
    })
}

/// Inverts an affine transform using `f64` intermediates.
///
/// Returns `None` for nonfinite inputs, determinants indistinguishable from
/// zero at this precision, or results that overflow `f32`.
pub fn inverse(matrix: &Matrix3x4) -> Option<Matrix3x4> {
    if !matrix.iter().flatten().all(|value| value.is_finite()) {
        return None;
    }
    let [[a, b, c, tx], [d, e, f, ty], [g, h, i, tz]] = matrix.map(|row| row.map(f64::from));
    let terms = [
        a * e * i,
        b * f * g,
        c * d * h,
        -c * e * g,
        -b * d * i,
        -a * f * h,
    ];
    let determinant = terms.iter().sum::<f64>();
    // Bound rounding error against the magnitude of the terms before cancellation.
    let roundoff = 4.0 * f64::EPSILON * terms.into_iter().map(f64::abs).sum::<f64>();
    if determinant.abs() <= roundoff {
        return None;
    }

    let adjugate = [
        [e * i - f * h, c * h - b * i, b * f - c * e],
        [f * g - d * i, a * i - c * g, c * d - a * f],
        [d * h - e * g, b * g - a * h, a * e - b * d],
    ];
    let inverse = adjugate.map(|row| {
        let [x, y, z] = row.map(|value| value / determinant);
        let translation = -(x * tx + y * ty + z * tz);
        [x as f32, y as f32, z as f32, translation as f32]
    });
    inverse
        .iter()
        .flatten()
        .all(|value| value.is_finite())
        .then_some(inverse)
}

#[inline]
fn linear_component([a, b, c, _]: [f32; 4], [x, y, z]: [f32; 3]) -> f32 {
    a * x + b * y + c * z
}

#[cfg(test)]
mod tests {
    use super::*;

    const INNER: Matrix3x4 = [
        [0.0, -1.0, 0.0, 3.0],
        [1.0, 0.0, 0.0, -4.0],
        [0.0, 0.0, 2.0, 5.0],
    ];

    #[test]
    fn points_and_vectors_differ_by_translation() {
        let input = [2.0, -3.0, 4.0];
        assert_eq!(transform_point(&INNER, input), [6.0, -2.0, 13.0]);
        assert_eq!(transform_vector(&INNER, input), [3.0, 2.0, 8.0]);
    }

    #[test]
    fn composition_applies_the_inner_transform_first() {
        let outer = [
            [2.0, 1.0, 0.0, 10.0],
            [0.0, -3.0, 1.0, -1.0],
            [1.0, 0.0, 4.0, 2.0],
        ];
        let combined = compose(&outer, &INNER);
        assert_eq!(
            combined,
            [
                [1.0, -2.0, 0.0, 12.0],
                [-3.0, 0.0, 2.0, 16.0],
                [0.0, -1.0, 8.0, 25.0],
            ]
        );
        assert_eq!(
            transform_point(&combined, [2.0, -3.0, 4.0]),
            [20.0, 18.0, 60.0]
        );
    }

    #[test]
    fn inverse_undoes_scale_shear_reflection_and_translation() {
        let matrix = [
            [4.0, -1.0, -2.0, 4.0],
            [4.0, 1.0, -2.0, -2.0],
            [4.0, -1.0, -3.0, 7.0],
        ];
        let expected = [
            [0.625, 0.125, -0.5, 1.25],
            [-0.5, 0.5, 0.0, 3.0],
            [1.0, 0.0, -1.0, 3.0],
        ];
        let inverse = inverse(&matrix).unwrap();
        assert_eq!(inverse, expected);
        let point = [2.0, -3.0, 4.0];
        assert_eq!(transform_point(&inverse, [7.0, -5.0, 6.0]), point);
        assert_eq!(transform_point(&compose(&matrix, &inverse), point), point);
    }

    #[test]
    fn inverse_handles_widely_different_finite_scales() {
        let tiny = 2.0f32.powi(-100);
        let huge = 2.0f32.powi(90);
        let matrix = [
            [tiny, 0.0, 0.0, 0.0],
            [0.0, huge, 0.0, 0.0],
            [0.0, 0.0, -huge, 0.0],
        ];
        assert_eq!(
            inverse(&matrix).unwrap(),
            [
                [tiny.recip(), 0.0, 0.0, 0.0],
                [0.0, huge.recip(), 0.0, 0.0],
                [0.0, 0.0, -huge.recip(), 0.0],
            ]
        );
    }

    #[test]
    fn inverse_rejects_singular_and_nonfinite_matrices() {
        // Row 2's linear component is exactly the sum of the first two.
        let singular = [
            [6_805_321.0, 3_141_592.0, 2_718_281.0, 0.0],
            [1_234_567.0, 7_503_209.0, 4_636_167.0, 0.0],
            [8_039_888.0, 10_644_801.0, 7_354_448.0, 0.0],
        ];
        assert!(inverse(&singular).is_none());

        let mut matrix = INNER;
        matrix[0][1] = f32::NAN;
        assert!(inverse(&matrix).is_none());
        matrix = INNER;
        matrix[0][3] = f32::INFINITY;
        assert!(inverse(&matrix).is_none());
    }

    #[test]
    fn inverse_rejects_results_that_overflow_f32() {
        let mut matrix = INNER;
        matrix[2][2] = f32::from_bits(1);
        matrix[2][3] = 0.0;
        assert!(inverse(&matrix).is_none());

        matrix[2][2] = 0.5;
        matrix[2][3] = f32::MAX;
        assert!(inverse(&matrix).is_none());
    }
}
