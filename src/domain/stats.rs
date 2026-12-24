//! Small statistics helpers (02 §§3–4). 🎓 `learn` exercise 2.

/// Standard normal CDF: the share of people expected below a given z-score.
///
/// Abramowitz & Stegun formula 26.2.17. It is defined for `z ≥ 0`; symmetry covers the rest.
pub fn normal_cdf(z: f32) -> f32 {
    const P: f32 = 0.231_641_9;
    const COEFFICIENTS: [f32; 5] = [
        0.319_381_53,
        -0.356_563_78,
        1.781_477_9,
        -1.821_255_9,
        1.330_274_5,
    ];

    let x = z.abs();
    let t = 1.0 / (1.0 + P * x);
    let density = (-0.5 * x * x).exp() / std::f32::consts::TAU.sqrt();
    // Horner's scheme for b1·t + b2·t² + … + b5·t⁵.
    let polynomial = COEFFICIENTS.iter().rev().fold(0.0, |sum, b| (sum + b) * t);
    let upper_tail = density * polynomial;

    if z >= 0.0 {
        1.0 - upper_tail
    } else {
        upper_tail
    }
}

/// Turns scores into positive shares that sum to 1. A smaller `tau` exaggerates differences.
///
/// The highest score is subtracted first, so `exp` cannot overflow.
pub fn softmax<const N: usize>(scores: &[f32; N], tau: f32) -> [f32; N] {
    let highest = scores.iter().copied().fold(f32::NEG_INFINITY, f32::max);
    let mut shares = scores.map(|score| ((score - highest) / tau).exp());
    let total: f32 = shares.iter().sum();
    for share in &mut shares {
        *share /= total;
    }
    shares
}

/// Scales a row to length 1. A row of zeros has no direction, so it stays as it is.
pub fn l2_normalise(row: &mut [f32]) {
    let length = row.iter().map(|value| value * value).sum::<f32>().sqrt();
    if length > 0.0 {
        for value in row {
            *value /= length;
        }
    }
}

/// The lower-triangular `L` with `L · Lᵀ = matrix`, or `None` if `matrix` is not positive
/// definite. Expects a square, symmetric matrix.
pub fn cholesky(matrix: &[Vec<f32>]) -> Option<Vec<Vec<f32>>> {
    let size = matrix.len();
    let mut lower = vec![vec![0.0_f32; size]; size];

    for row in 0..size {
        for column in 0..=row {
            let known: f32 = (0..column).map(|k| lower[row][k] * lower[column][k]).sum();
            let rest = matrix[row][column] - known;

            lower[row][column] = if row == column {
                if rest <= 0.0 {
                    return None;
                }
                rest.sqrt()
            } else {
                rest / lower[column][column]
            };
        }
    }
    Some(lower)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn normal_cdf_matches_reference_values() {
        let reference = [
            (-3.0, 0.001_349_9),
            (-1.0, 0.158_655_25),
            (0.0, 0.5),
            (0.5, 0.691_462_5),
            (1.0, 0.841_344_8),
            (1.96, 0.975_002_1),
            (3.0, 0.998_650_1),
        ];
        for (z, expected) in reference {
            let actual = normal_cdf(z);
            assert!((actual - expected).abs() < 1e-6, "z = {z}: {actual}");
        }
    }

    #[test]
    fn normal_cdf_is_symmetric() {
        for z in [0.1, 0.7, 1.3, 2.9] {
            assert!((normal_cdf(z) + normal_cdf(-z) - 1.0).abs() < 1e-6);
        }
    }

    #[test]
    fn softmax_sums_to_one_and_keeps_the_order() {
        let shares = softmax(&[0.4, -1.0, 2.0, 0.0], 0.5);
        assert!((shares.iter().sum::<f32>() - 1.0).abs() < 1e-6);
        assert!(shares[2] > shares[0] && shares[0] > shares[3] && shares[3] > shares[1]);
    }

    #[test]
    fn softmax_of_equal_scores_is_even() {
        assert_eq!(softmax(&[1.5; 4], 0.5), [0.25; 4]);
    }

    #[test]
    fn softmax_survives_extreme_scores() {
        assert_eq!(softmax(&[1000.0, 0.0], 0.5), [1.0, 0.0]);
    }

    #[test]
    fn l2_normalise_gives_unit_length() {
        let mut row = [3.0, 0.0, -4.0];
        l2_normalise(&mut row);
        for (actual, expected) in row.into_iter().zip([0.6, 0.0, -0.8]) {
            assert!((actual - expected).abs() < 1e-6);
        }
    }

    #[test]
    fn l2_normalise_leaves_zeros_alone() {
        let mut row = [0.0; 3];
        l2_normalise(&mut row);
        assert_eq!(row, [0.0; 3]);
    }

    #[test]
    fn cholesky_multiplies_back_to_the_input() {
        let matrix = vec![
            vec![1.0, 0.5, 0.2],
            vec![0.5, 1.0, -0.3],
            vec![0.2, -0.3, 1.0],
        ];
        let lower = cholesky(&matrix).unwrap();
        for i in 0..3 {
            for j in 0..3 {
                let product: f32 = (0..3).map(|k| lower[i][k] * lower[j][k]).sum();
                assert!((product - matrix[i][j]).abs() < 1e-6);
                assert!(j <= i || lower[i][j] == 0.0);
            }
        }
    }

    #[test]
    fn cholesky_rejects_an_impossible_matrix() {
        assert_eq!(cholesky(&[vec![1.0, 2.0], vec![2.0, 1.0]]), None);
    }
}
