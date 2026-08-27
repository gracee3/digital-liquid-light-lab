# Materials and optics

Bootstrap materials are editable examples, not calibrated datasets. Each declares its basis. Water-like values are approximate; oil/glycerin examples are illustrative; Impossible Violet is artistic. Numeric values are explicitly uncalibrated.

Absorption and scattering are three RGB coefficients per metre. They are renderer-friendly approximations and must not be described as spectral data. Future wavelength-sampled inputs need a new schema and provenance. Viscosity, density, thermal, phase, and artistic controls are validated for finite, physically non-negative domains without claiming a full constitutive model.

For the first Closed Saturated Thin-Gap Cell, exactly two physical liquid phases fill
the gap. Phase 0 may be optically clear but remains material with physical and optical
properties; it is not empty space. Phase 1 is the contrasting/dispersed liquid. Pigments
are independent bounded optical species carried by a named phase, so multiple visible
colors do not require more physical phases. Conceptual per-phase areal amounts `q_i`
supply optical path thickness without claiming vertical layer order. These are planning
semantics only and do not change the current asset schema or select a storage format.
