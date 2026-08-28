use crate::contract::{Grid, ResearchError};

fn require_cells(grid: &Grid, values: &[f64]) -> Result<(), ResearchError> {
    if values.len() != grid.cell_count() {
        Err(ResearchError::new(
            "invalid-field-length-v1",
            "cell field length mismatch",
        ))
    } else if values.iter().any(|v| !v.is_finite()) {
        Err(ResearchError::new(
            "invalid-state-nonfinite-v1",
            "cell field is nonfinite",
        ))
    } else {
        Ok(())
    }
}
fn require_faces(grid: &Grid, values: &[f64]) -> Result<(), ResearchError> {
    if values.len() != grid.face_count() {
        Err(ResearchError::new(
            "invalid-field-length-v1",
            "face field length mismatch",
        ))
    } else if values.iter().any(|v| !v.is_finite()) {
        Err(ResearchError::new(
            "invalid-state-nonfinite-v1",
            "face field is nonfinite",
        ))
    } else {
        Ok(())
    }
}

pub fn cell_inner(grid: &Grid, a: &[f64], b: &[f64]) -> Result<f64, ResearchError> {
    require_cells(grid, a)?;
    require_cells(grid, b)?;
    let mut s = 0.0;
    for i in 0..a.len() {
        s += grid.cell_area() * a[i] * b[i];
    }
    finite_scalar(s)
}
pub fn face_inner(grid: &Grid, a: &[f64], b: &[f64]) -> Result<f64, ResearchError> {
    require_faces(grid, a)?;
    require_faces(grid, b)?;
    let mut s = 0.0;
    for i in grid.interior_face_indices() {
        let f = &grid.faces()[i];
        s += f.area() * f.distance() * a[i] * b[i];
    }
    finite_scalar(s)
}
pub fn inventory(grid: &Grid, u: &[f64]) -> Result<f64, ResearchError> {
    require_cells(grid, u)?;
    let mut s = 0.0;
    for &v in u {
        s += grid.cell_area() * v;
    }
    finite_scalar(s)
}
pub fn interpolate(grid: &Grid, u: &[f64]) -> Result<Vec<f64>, ResearchError> {
    require_cells(grid, u)?;
    let mut out = vec![0.0; grid.face_count()];
    for i in grid.interior_face_indices() {
        let f = &grid.faces()[i];
        out[i] = 0.5 * (u[f.lower().expect("interior")] + u[f.higher().expect("interior")]);
    }
    finite_vec(out)
}
pub fn interpolation_adjoint(grid: &Grid, x: &[f64]) -> Result<Vec<f64>, ResearchError> {
    require_faces(grid, x)?;
    let mut out = vec![0.0; grid.cell_count()];
    for i in grid.interior_face_indices() {
        let f = &grid.faces()[i];
        let v = 0.5 * f.area() * f.distance() * x[i] / grid.cell_area();
        out[f.lower().expect("interior")] += v;
        out[f.higher().expect("interior")] += v;
    }
    finite_vec(out)
}
pub fn gradient(grid: &Grid, u: &[f64]) -> Result<Vec<f64>, ResearchError> {
    require_cells(grid, u)?;
    let mut out = vec![0.0; grid.face_count()];
    for i in grid.interior_face_indices() {
        let f = &grid.faces()[i];
        out[i] =
            (u[f.higher().expect("interior")] - u[f.lower().expect("interior")]) / f.distance();
    }
    finite_vec(out)
}
pub fn divergence(grid: &Grid, x: &[f64]) -> Result<Vec<f64>, ResearchError> {
    require_faces(grid, x)?;
    let mut out = vec![0.0; grid.cell_count()];
    for (i, f) in grid.faces().iter().enumerate() {
        if let (Some(l), Some(r)) = (f.lower(), f.higher()) {
            let v = f.area() * x[i] / grid.cell_area();
            out[l] += v;
            out[r] -= v;
        } else if x[i].to_bits() != 0 {
            return Err(ResearchError::new(
                "invalid-boundary-flux-v1",
                "exterior flux must be positive exact zero",
            ));
        }
    }
    finite_vec(out)
}
pub fn laplacian(grid: &Grid, u: &[f64]) -> Result<Vec<f64>, ResearchError> {
    divergence(grid, &gradient(grid, u)?)
}
pub fn variable_coefficient(grid: &Grid, a: &[f64], u: &[f64]) -> Result<Vec<f64>, ResearchError> {
    require_faces(grid, a)?;
    let g = gradient(grid, u)?;
    let mut ag = vec![0.0; g.len()];
    for i in grid.interior_face_indices() {
        if !a[i].is_finite() || a[i] < 0.0 {
            return Err(ResearchError::new(
                "invalid-coefficient-domain-v1",
                "face coefficient must be finite and nonnegative",
            ));
        }
        ag[i] = a[i] * g[i];
    }
    divergence(grid, &ag)
}
pub fn harmonic_positive(grid: &Grid, x: &[f64]) -> Result<Vec<f64>, ResearchError> {
    require_cells(grid, x)?;
    if x.iter().any(|v| !v.is_finite() || *v <= 0.0) {
        return Err(ResearchError::new(
            "invalid-coefficient-domain-v1",
            "harmonic inputs must be finite and positive",
        ));
    }
    let mut out = vec![0.0; grid.face_count()];
    for i in grid.interior_face_indices() {
        let f = &grid.faces()[i];
        let l = x[f.lower().expect("interior")];
        let r = x[f.higher().expect("interior")];
        out[i] = 2.0 / (1.0 / l + 1.0 / r);
    }
    finite_vec(out)
}
pub fn quartic_w(phi: f64) -> f64 {
    phi * phi * (1.0 - phi) * (1.0 - phi)
}
pub fn quartic_divided_difference(a: f64, d: f64) -> f64 {
    a + d - 2.0 * (a * a + a * d + d * d) + (a * a * a + a * a * d + a * d * d + d * d * d)
}
pub fn free_energy(
    grid: &Grid,
    b: &[f64],
    q1: &[f64],
    potential: &[f64],
    c_gamma: f64,
    ell: f64,
    rho0: f64,
    delta_rho: f64,
) -> Result<f64, ResearchError> {
    require_cells(grid, b)?;
    require_cells(grid, q1)?;
    require_cells(grid, potential)?;
    if !ell.is_finite()
        || ell <= 0.0
        || !c_gamma.is_finite()
        || c_gamma < 0.0
        || !rho0.is_finite()
        || !delta_rho.is_finite()
    {
        return Err(ResearchError::new(
            "invalid-material-domain-v1",
            "ell must be positive",
        ));
    }
    let mut phi = vec![0.0; b.len()];
    for i in 0..b.len() {
        if !b[i].is_finite() || b[i] <= 0.0 {
            return Err(ResearchError::new(
                "invalid-gap-domain-v1",
                "gap must be positive",
            ));
        }
        phi[i] = q1[i] / b[i];
    }
    let ib = interpolate(grid, b)?;
    let g = gradient(grid, &phi)?;
    let mut e = 0.0;
    for i in 0..b.len() {
        e += grid.cell_area()
            * (c_gamma * b[i] * quartic_w(phi[i]) / ell
                + (rho0 * b[i] + delta_rho * q1[i]) * potential[i]);
    }
    for i in grid.interior_face_indices() {
        let f = &grid.faces()[i];
        e += c_gamma * ell * 0.5 * f.area() * f.distance() * ib[i] * g[i] * g[i];
    }
    finite_scalar(e)
}

fn finite_scalar(value: f64) -> Result<f64, ResearchError> {
    if value.is_finite() {
        Ok(value)
    } else {
        Err(ResearchError::new(
            "nonfinite-operator-output-v1",
            "operator scalar output is nonfinite",
        ))
    }
}

fn finite_vec(value: Vec<f64>) -> Result<Vec<f64>, ResearchError> {
    if value.iter().all(|v| v.is_finite()) {
        Ok(value)
    } else {
        Err(ResearchError::new(
            "nonfinite-operator-output-v1",
            "operator field output is nonfinite",
        ))
    }
}
