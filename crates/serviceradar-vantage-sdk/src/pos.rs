// SPDX-License-Identifier: Apache-2.0
//! Normalized, integration-scoped point-of-sale events.
use serde::{Deserialize, Deserializer, Serialize, de::Error};
use time::{PrimitiveDateTime, macros::format_description};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PosEventType {
    Sale,
    Refund,
    Void,
    NoSale,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PosEvent {
    #[serde(deserialize_with = "string_enum")]
    schema: Schema,
    #[serde(deserialize_with = "reference")]
    event_id: String,
    #[serde(deserialize_with = "reference")]
    terminal_ref: String,
    #[serde(deserialize_with = "string_enum")]
    event_type: PosEventType,
    #[serde(deserialize_with = "timestamp")]
    occurred_at: String,
    // Explicit null represents an unknown bound. A missing field is invalid.
    #[serde(deserialize_with = "uncertainty")]
    time_uncertainty_us: Option<u64>,
    #[serde(
        default,
        deserialize_with = "transaction",
        skip_serializing_if = "Option::is_none"
    )]
    transaction_ref: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
enum Schema {
    #[serde(rename = "vantage.pos.event.v1")]
    V1,
}

impl PosEvent {
    pub fn event_id(&self) -> &str {
        &self.event_id
    }
    pub fn terminal_ref(&self) -> &str {
        &self.terminal_ref
    }
    pub fn event_type(&self) -> PosEventType {
        self.event_type
    }
    pub fn occurred_at(&self) -> &str {
        &self.occurred_at
    }
    pub fn time_uncertainty_us(&self) -> Option<u64> {
        self.time_uncertainty_us
    }
    pub fn transaction_ref(&self) -> Option<&str> {
        self.transaction_ref.as_deref()
    }
}

// Serde also accepts externally tagged objects for unit variants. The wire
// schema only allows strings.
fn string_enum<'de, D: Deserializer<'de>, T: serde::de::DeserializeOwned>(
    input: D,
) -> Result<T, D::Error> {
    let value = String::deserialize(input)?;
    T::deserialize(serde::de::value::StringDeserializer::new(value))
}

fn reference<'de, D: Deserializer<'de>>(input: D) -> Result<String, D::Error> {
    let id = String::deserialize(input)?;
    if !(1..=128).contains(&id.len())
        || !id
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'_' | b'-'))
    {
        return Err(D::Error::custom("invalid POS reference"));
    }
    Ok(id)
}

fn transaction<'de, D: Deserializer<'de>>(input: D) -> Result<Option<String>, D::Error> {
    reference(input).map(Some)
}

fn timestamp<'de, D: Deserializer<'de>>(input: D) -> Result<String, D::Error> {
    let value = String::deserialize(input)?;
    let format =
        format_description!("[year]-[month]-[day]T[hour]:[minute]:[second].[subsecond digits:6]Z");
    if value.len() != 27 || PrimitiveDateTime::parse(&value, format).is_err() {
        return Err(D::Error::custom(
            "expected UTC timestamp with six fractional digits",
        ));
    }
    Ok(value)
}

fn uncertainty<'de, D: Deserializer<'de>>(input: D) -> Result<Option<u64>, D::Error> {
    let bound = Option::<u64>::deserialize(input)?;
    if bound.is_some_and(|n| n > (1 << 53) - 1) {
        return Err(D::Error::custom(
            "clock uncertainty exceeds JSON safe range",
        ));
    }
    Ok(bound)
}
