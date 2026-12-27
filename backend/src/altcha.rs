use crate::error::CoreError;
use base64::{engine::general_purpose::STANDARD as BASE64, Engine as _};
use serde_json::{json, Value};
use sha2::{Digest, Sha256, Sha384, Sha512};

pub fn solve_altcha(challenge: &Value) -> Result<String, CoreError> {
    let object = challenge
        .as_object()
        .ok_or_else(|| CoreError::InvalidCard("ALTCHA challenge is not an object".into()))?;
    let algorithm = object
        .get("algorithm")
        .and_then(Value::as_str)
        .ok_or_else(|| CoreError::InvalidCard("missing ALTCHA algorithm".into()))?;
    let target = object
        .get("challenge")
        .and_then(Value::as_str)
        .ok_or_else(|| CoreError::InvalidCard("missing ALTCHA challenge".into()))?;
    let salt = object
        .get("salt")
        .and_then(Value::as_str)
        .ok_or_else(|| CoreError::InvalidCard("missing ALTCHA salt".into()))?;
    let max_number = object
        .get("maxnumber")
        .and_then(Value::as_u64)
        .ok_or_else(|| CoreError::InvalidCard("missing ALTCHA maxnumber".into()))?;
    if !matches!(algorithm, "SHA-256" | "SHA-384" | "SHA-512") {
        return Err(CoreError::InvalidCard(
            "unsupported ALTCHA algorithm".into(),
        ));
    }
    for number in 0..=max_number {
        let input = format!("{salt}{number}");
        let digest = match algorithm {
            "SHA-256" => hex::encode(Sha256::digest(input.as_bytes())),
            "SHA-384" => hex::encode(Sha384::digest(input.as_bytes())),
            "SHA-512" => hex::encode(Sha512::digest(input.as_bytes())),
            _ => unreachable!(),
        };
        if digest != target {
            continue;
        }
        let solution = json!({
            "algorithm": algorithm,
            "challenge": target,
            "number": number,
            "salt": salt,
            "signature": object.get("signature"),
        });
        return Ok(BASE64.encode(serde_json::to_string(&solution)?));
    }
    Err(CoreError::InvalidCard("ALTCHA challenge unsolved".into()))
}
