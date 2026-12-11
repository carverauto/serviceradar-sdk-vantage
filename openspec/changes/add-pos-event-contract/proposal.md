# Change: Add the point-of-sale event contract

## Why

Camera applications need a common way to accept register activity and place it on a video
timeline. POS adapters need stable event identifiers and explicit source timing so recordings can
be correlated consistently across retries and across Rust and Python clients.

## What Changes

- Define `vantage.pos.event.v1`, a small, versioned envelope for normalized register events.
- Add Rust and Python types and validation, and publish synthetic wire conformance vectors.

## Impact

- Affected capability is POS event ingestion.
- The SDK models and validates the event. Deployments own source authentication, terminal-to-camera
  mapping and access policy.
