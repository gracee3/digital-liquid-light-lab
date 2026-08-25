# ADR 0004: Validated data-driven assets

Status: Accepted

Context: Material and quality choices affect output and must remain inspectable.

Decision: Store editable TOML with stable IDs, required material basis, strict validation, and explicit scene references.

Consequences: Schema changes require migration; provenance is visible and reproducible.

Alternatives: Compile-time constants or opaque binary assets.

Reconsider when: scale or tooling demonstrates a concrete need for another canonical format.

