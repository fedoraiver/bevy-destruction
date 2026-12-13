pub(super) type V3 = [f64; 3];
pub(super) type V6 = [f64; 6];
pub(super) type M3 = [[f64; 3]; 3];
pub(super) type M6 = [[f64; 6]; 6];

pub(super) fn dot(a: &[f64], b: &[f64]) -> f64 {
    a.iter().zip(b).map(|(a, b)| a * b).sum()
}
pub(super) fn dot6(a: &V6, b: &V6) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2] + a[3] * b[3] + a[4] * b[4] + a[5] * b[5]
}
pub(super) fn add3(a: V3, b: V3) -> V3 {
    std::array::from_fn(|i| a[i] + b[i])
}
pub(super) fn sub3(a: V3, b: V3) -> V3 {
    std::array::from_fn(|i| a[i] - b[i])
}
pub(super) fn scale3(a: V3, k: f64) -> V3 {
    a.map(|a| a * k)
}
pub(super) fn dot3(a: V3, b: V3) -> f64 {
    dot(&a, &b)
}
pub(super) fn norm3(a: V3) -> f64 {
    dot3(a, a).sqrt()
}
pub(super) fn cross3(a: V3, b: V3) -> V3 {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}
pub(super) fn identity3() -> M3 {
    [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]]
}
pub(super) fn outer3(a: V3, b: V3) -> M3 {
    std::array::from_fn(|i| std::array::from_fn(|j| a[i] * b[j]))
}
pub(super) fn skew3([x, y, z]: V3) -> M3 {
    [[0.0, -z, y], [z, 0.0, -x], [-y, x, 0.0]]
}
pub(super) fn mul3(a: M3, x: V3) -> V3 {
    a.map(|row| dot3(row, x))
}
pub(super) fn addm3(a: M3, b: M3) -> M3 {
    std::array::from_fn(|i| add3(a[i], b[i]))
}
pub(super) fn subm3(a: M3, b: M3) -> M3 {
    std::array::from_fn(|i| sub3(a[i], b[i]))
}
pub(super) fn scale_m3(a: M3, k: f64) -> M3 {
    a.map(|row| scale3(row, k))
}
pub(super) fn transpose3(a: M3) -> M3 {
    std::array::from_fn(|i| std::array::from_fn(|j| a[j][i]))
}
pub(super) fn mulm3(a: M3, b: M3) -> M3 {
    std::array::from_fn(|i| std::array::from_fn(|j| (0..3).map(|k| a[i][k] * b[k][j]).sum()))
}
pub(super) fn mul6(a: M6, b: V6) -> V6 {
    a.map(|row| dot(&row, &b))
}
pub(super) fn transpose_mul_vec6(a: M6, b: V6) -> V6 {
    std::array::from_fn(|i| (0..6).map(|j| a[j][i] * b[j]).sum())
}

/// Block form of the interface Jacobian: [sign I, arm; 0, spin I].
pub(super) struct Jacobian {
    sign: f64,
    arm: M3,
    spin: f64,
}

impl Jacobian {
    pub(super) fn new(offset: V3, sign: f64, length_scale: f64) -> Self {
        Self {
            sign,
            arm: skew3(offset.map(|value| -sign * value / length_scale)),
            spin: sign / length_scale,
        }
    }

    pub(super) fn accumulate(&self, sum: &mut [Compensated; 6], high: &V6, low: Option<&V6>) {
        for axis in 0..3 {
            // Multiplication by the endpoint sign is exact.
            sum[axis].add(self.sign * high[axis]);
            if let Some(low) = low {
                sum[axis].add(self.sign * low[axis]);
            }
            for (j, &coefficient) in self.arm[axis].iter().enumerate() {
                if coefficient != 0.0 {
                    sum[axis].product(coefficient, high[j + 3]);
                    if let Some(low) = low {
                        sum[axis].product(coefficient, low[j + 3]);
                    }
                }
            }
            sum[axis + 3].product(self.spin, high[axis + 3]);
            if let Some(low) = low {
                sum[axis + 3].product(self.spin, low[axis + 3]);
            }
        }
    }

    pub(super) fn transpose_mul(&self, traction: V6) -> V6 {
        let [x, y, z, rx, ry, rz] = traction;
        let [a, b, c] = scale3([x, y, z], self.sign);
        let [d, e, f] = add3(
            mul3(transpose3(self.arm), [x, y, z]),
            scale3([rx, ry, rz], self.spin),
        );
        [a, b, c, d, e, f]
    }
}

pub(super) struct PatchStiffness {
    pub(super) translation: M3,
    pub(super) rotation: M3,
}

impl PatchStiffness {
    pub(super) fn traction(&self, deformation: V6) -> V6 {
        let [x, y, z, rx, ry, rz] = deformation;
        let [a, b, c] = mul3(self.translation, [x, y, z]);
        let [d, e, f] = mul3(self.rotation, [rx, ry, rz]);
        [a, b, c, d, e, f]
    }

    /// Accumulate J_i^T diag(T, R) J_j. T is symmetric, so both coupling blocks
    /// use the same two products T * arm. Keep the original order within each dot product.
    pub(super) fn assemble(
        &self,
        endpoints: [(Option<usize>, &Jacobian); 2],
        rows: &mut [std::collections::BTreeMap<usize, M6>],
    ) {
        let coupling = endpoints.map(|(_, jacobian)| mulm3(self.translation, jacobian.arm));
        for (i, (row, left)) in endpoints.into_iter().enumerate() {
            let Some(row) = row else { continue };
            for (j, (column, right)) in endpoints.into_iter().enumerate() {
                let Some(column) = column else { continue };
                let block = rows[row].entry(column).or_insert([[0.0; 6]; 6]);
                let bending = mulm3(transpose3(left.arm), coupling[j]);
                for r in 0..3 {
                    for c in 0..3 {
                        block[r][c] += left.sign * right.sign * self.translation[r][c];
                        block[r][c + 3] += left.sign * coupling[j][r][c];
                        block[r + 3][c] += right.sign * coupling[i][c][r];
                        block[r + 3][c + 3] +=
                            bending[r][c] + left.spin * (self.rotation[r][c] * right.spin);
                    }
                }
            }
        }
    }
}

#[derive(Clone, Copy, Default)]
pub(super) struct Compensated {
    pub(super) high: f64,
    pub(super) low: f64,
}

impl Compensated {
    pub(super) fn add(&mut self, value: f64) {
        let sum = self.high + value;
        let virtual_value = sum - self.high;
        let error = (self.high - (sum - virtual_value)) + (value - virtual_value);
        let tail = self.low + error;
        self.high = sum + tail;
        self.low = tail - (self.high - sum);
    }

    pub(super) fn product(&mut self, a: f64, b: f64) {
        let product = a * b;
        self.add(product);
        self.add(a.mul_add(b, -product));
    }

    pub(super) fn value(self) -> f64 {
        self.high + self.low
    }
}
