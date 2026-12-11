## ADDED Requirements

### Requirement: Versioned POS Event Envelope

The SDK SHALL expose the same closed `vantage.pos.event.v1` JSON envelope in Rust and Python.
The envelope SHALL accept only these fields:

| Field | Type and meaning |
| --- | --- |
| `schema` | Literal `vantage.pos.event.v1` |
| `event_id` | Required opaque source event ID, unique within one integration and stable across retries |
| `terminal_ref` | Required opaque terminal ID scoped to that integration |
| `event_type` | One of `sale`, `refund`, `void` or `no_sale` |
| `occurred_at` | Source event time as `YYYY-MM-DDTHH:MM:SS.ffffffZ` |
| `time_uncertainty_us` | Required integer in microseconds from 0 to 2^53 - 1, or `null` when unknown |
| `transaction_ref` | Opaque transaction ID for relating separate events about a transaction. Omit when unavailable. |

Opaque IDs SHALL be 1 to 128 characters from ASCII letters, digits, underscore and hyphen. Adapters
SHALL populate them with non-sensitive references, generating opaque aliases when source
identifiers contain sensitive values. The SDK SHALL reject unknown versions, event
types and unrelated fields, including raw receipts, payment card data and free text. Retries
SHALL reuse the original normalized payload, and a distinct event such as a refund SHALL use a
new `event_id` even when it shares the sale's `transaction_ref`.

#### Scenario: Same transaction, distinct events
- **WHEN** an adapter emits a sale and later emits its refund
- **THEN** both events can share an opaque transaction reference and have distinct event IDs

#### Scenario: Unknown source clock uncertainty
- **WHEN** a source supplies an event timestamp but its clock uncertainty is unknown
- **THEN** the SDK preserves `null` and the original timestamp through serialization

#### Scenario: Raw receipt rejected
- **WHEN** a request includes a field containing a raw receipt or payment credentials
- **THEN** the SDK rejects the event as outside the envelope

### Requirement: POS Event Conformance

The SDK SHALL publish synthetic JSON vectors for valid and invalid POS events under
`conformance/vectors/`. Rust and Python SHALL agree on field values and validation outcomes.

#### Scenario: Interoperable event
- **WHEN** a conforming Rust or Python client reads the same sale vector
- **THEN** both return the same event ID, terminal reference, event type, source timestamp and uncertainty
