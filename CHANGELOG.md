# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

## [0.1.0-rc.1] — 2026-04-20

Initial release of the Ticksupply Rust client.

### Added

- Async-only client covering the full Ticksupply public API: exchanges and instruments, datastreams, subscriptions, exports, availability, export schemas, and billing.
- Typed `Error` enum with a variant per documented API error code, a forward-compatible catchall, and `request_id` on every API error for support and log correlation.
- Automatic retries with exponential backoff for network and rate-limit errors; mutating requests are retried only when an idempotency key is supplied.
- Auto-pagination helpers (`Page<T>` and `.stream()`) on every list endpoint.
- Ergonomic timestamp handling via a `Nanos` newtype and `IntoTimestamp` trait, with optional `chrono` (default) and `time` integrations behind feature flags.
- Configuration via constructor arguments or the `TICKSUPPLY_API_KEY` environment variable.
- Runnable examples covering the common flows: listing catalog data, paginating subscriptions, creating and downloading exports, and streaming live results.
