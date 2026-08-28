use serde::Serialize;

use crate::ResearchError;

/// Serializes evidence without adding a second serialization dependency. The
/// `toml` value is used only as a serde data model; the emitted bytes are JSON.
pub fn to_evidence_json<T: Serialize>(value: &T) -> Result<String, ResearchError> {
    let value = toml::Value::try_from(value)
        .map_err(|error| ResearchError::new("evidence-serialization-v1", error.to_string()))?;
    let mut output = String::new();
    write_json(&value, &mut output);
    output.push('\n');
    Ok(output)
}

fn write_json(value: &toml::Value, output: &mut String) {
    match value {
        toml::Value::String(value) => write_string(value, output),
        toml::Value::Integer(value) => output.push_str(&value.to_string()),
        toml::Value::Float(value) => output.push_str(&value.to_string()),
        toml::Value::Boolean(value) => output.push_str(if *value { "true" } else { "false" }),
        toml::Value::Datetime(value) => write_string(&value.to_string(), output),
        toml::Value::Array(values) => {
            output.push('[');
            for (index, value) in values.iter().enumerate() {
                if index > 0 {
                    output.push(',');
                }
                write_json(value, output);
            }
            output.push(']');
        }
        toml::Value::Table(table) => {
            output.push('{');
            for (index, (key, value)) in table.iter().enumerate() {
                if index > 0 {
                    output.push(',');
                }
                write_string(key, output);
                output.push(':');
                write_json(value, output);
            }
            output.push('}');
        }
    }
}

fn write_string(value: &str, output: &mut String) {
    output.push('"');
    for character in value.chars() {
        match character {
            '"' => output.push_str("\\\""),
            '\\' => output.push_str("\\\\"),
            '\n' => output.push_str("\\n"),
            '\r' => output.push_str("\\r"),
            '\t' => output.push_str("\\t"),
            character if character <= '\u{1f}' => {
                const HEX: &[u8; 16] = b"0123456789abcdef";
                let byte = character as u8;
                output.push_str("\\u00");
                output.push(char::from(HEX[usize::from(byte >> 4)]));
                output.push(char::from(HEX[usize::from(byte & 0x0f)]));
            }
            character => output.push(character),
        }
    }
    output.push('"');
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
            "{\"enabled\":true,\"name\":\"a\\n\\\"b\",\"values\":[1,-2.5]}\n"
        );
    }
}
