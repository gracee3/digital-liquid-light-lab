use serde::Serialize;

use crate::ResearchError;

/// Serializes evidence as compact deterministic JSON in Serde field order. The JSON
/// path retains the full `u64` domain needed for native floating-point bit evidence.
pub fn to_evidence_json<T: Serialize>(value: &T) -> Result<String, ResearchError> {
    let mut output = serde_json::to_string(value)
        .map_err(|error| ResearchError::new("evidence-serialization-v1", error.to_string()))?;
    output.push('\n');
    Ok(output)
}

#[cfg(test)]
mod tests {
    use serde::Serialize;

    use super::to_evidence_json;

    #[derive(Serialize)]
    struct Fixture {
        name: &'static str,
        values: [f64; 2],
        enabled: bool,
    }

    #[test]
    fn project_json_encoder_is_deterministic_and_escapes_strings() {
        let fixture = Fixture {
            name: "a\n\"b",
            values: [1.0, -2.5],
            enabled: true,
        };
        assert_eq!(
            to_evidence_json(&fixture).unwrap(),
            "{\"name\":\"a\\n\\\"b\",\"values\":[1.0,-2.5],\"enabled\":true}\n"
        );
    }

    #[test]
    fn project_json_encoder_retains_the_full_u64_domain() {
        assert_eq!(
            to_evidence_json(&u64::MAX).unwrap(),
            "18446744073709551615\n"
        );
    }
}
