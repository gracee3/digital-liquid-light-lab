#![allow(clippy::cast_precision_loss, clippy::float_cmp, clippy::useless_vec)]

use liquid_light_h_research::contract::{DEFAULT_EVIDENCE_ROOT, FaceAxis};
use liquid_light_h_research::operators_cpu::{
    cell_inner, divergence, face_inner, free_energy, gradient, harmonic_positive, interpolate,
    interpolation_adjoint, inventory, laplacian, quartic_divided_difference, quartic_w,
    variable_coefficient,
};
use liquid_light_h_research::{CertifiedGapIncrement, Grid, RunCard};

#[test]
fn canonical_fixture_and_strict_geometry() {
    let bytes = include_bytes!("fixtures/run-cards/v1/tiny-fixed.toml");
    let resolved = RunCard::parse_and_validate(bytes).unwrap();
    assert_eq!(resolved.card().evidence.root, DEFAULT_EVIDENCE_ROOT);
    assert_eq!(resolved.canonical_bytes(), bytes);
    let forged_endpoint = String::from_utf8(bytes.to_vec())
        .unwrap()
        .replace("b_next = [1.0]", "b_next = [0.9]");
    assert_eq!(
        RunCard::parse_and_validate(forged_endpoint.as_bytes())
            .unwrap_err()
            .reason,
        "invalid-gap-endpoint-v1"
    );
    let grid = resolved.grid();
    assert_eq!(
        (grid.nx(), grid.ny(), grid.hx(), grid.hy()),
        (1, 1, 0.5, 0.25)
    );
    let bad = String::from_utf8(bytes.to_vec())
        .unwrap()
        .replace("hy = 0.25", "hy = 0.25\ncell_areas = [0.125]");
    assert_eq!(
        RunCard::parse_and_validate(bad.as_bytes())
            .unwrap_err()
            .reason,
        "unsupported-grid-unequal-area-v1"
    );
}

#[test]
fn catalogs_are_row_major_x_then_y_and_boundaries_zero() {
    let g = Grid::new_uniform_equal_area(2, 2, 0.5, 0.25).unwrap();
    assert_eq!(g.face_count(), 12);
    assert!(g.faces()[..6].iter().all(|f| f.axis() == FaceAxis::X));
    assert!(g.faces()[6..].iter().all(|f| f.axis() == FaceAxis::Y));
    assert_eq!(
        (g.faces()[1].lower(), g.faces()[1].higher()),
        (Some(0), Some(1))
    );
    assert_eq!(
        (g.faces()[8].lower(), g.faces()[8].higher()),
        (Some(0), Some(2))
    );
    assert!(
        g.faces()
            .iter()
            .filter(|f| f.lower().is_none() || f.higher().is_none())
            .all(|f| f.exterior_flux().to_bits() == 0)
    );
}

#[test]
fn sbp_interpolation_and_nullspace_identities() {
    let g = Grid::new_uniform_equal_area(3, 2, 0.7, 0.2).unwrap();
    let u = vec![0.2, -0.3, 1.1, 0.7, -0.2, 0.4];
    let mut x = vec![0.0; g.face_count()];
    for i in g.interior_face_indices() {
        x[i] = (i as f64 + 0.5) / 7.0;
    }
    let lhs = cell_inner(&g, &u, &divergence(&g, &x).unwrap()).unwrap();
    let rhs = -face_inner(&g, &gradient(&g, &u).unwrap(), &x).unwrap();
    assert!((lhs - rhs).abs() < 2e-15);
    let iu = interpolate(&g, &u).unwrap();
    let adj = interpolation_adjoint(&g, &x).unwrap();
    assert!((face_inner(&g, &x, &iu).unwrap() - cell_inner(&g, &adj, &u).unwrap()).abs() < 2e-15);
    assert!(
        laplacian(&g, &vec![3.0; 6])
            .unwrap()
            .iter()
            .all(|v| v.to_bits() == 0)
    );
    let a = harmonic_positive(&g, &vec![1.0, 2.0, 3.0, 4.0, 5.0, 6.0]).unwrap();
    let lu = variable_coefficient(&g, &a, &u).unwrap();
    assert!(cell_inner(&g, &u, &lu).unwrap() <= 0.0);
}

#[test]
fn quartic_polynomial_handles_equal_endpoints() {
    for &(a, d) in &[(0.2, 0.8), (0.3, 0.3), (-0.1, 1.2)] {
        let p = quartic_divided_difference(a, d);
        let expected = if a == d {
            2.0 * a * (1.0 - a) * (1.0 - 2.0 * a)
        } else {
            (quartic_w(d) - quartic_w(a)) / (d - a)
        };
        assert!((p - expected).abs() < 2e-14);
    }
}

#[test]
fn dependent_last_is_structural() {
    let c = CertifiedGapIncrement::dependent_last(3, 2, &[(0, 0.1), (1, 0.2)]).unwrap();
    assert!(c.structural_sum_zero());
    assert_eq!(c.nondependent_order(), vec![0, 1]);
    assert_eq!(
        (c.nondependent_sum() + c.delta_v()[2]).to_bits(),
        0.0f64.to_bits()
    );
}

#[test]
fn independent_energy_and_inventory_anchors() {
    let g = Grid::new_uniform_equal_area(1, 1, 2.0, 1.0).unwrap();
    assert_eq!(inventory(&g, &[0.5]).unwrap(), 1.0);
    let e = free_energy(&g, &[1.0], &[0.5], &[2.0], 1.0, 0.5, 3.0, 4.0).unwrap();
    assert!((e - 20.25).abs() < 1e-14);
}
