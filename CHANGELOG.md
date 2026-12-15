# Changelog

## [0.3.1] - 2026-12-15
### Changed
- `build.rs` compiles `uwm.proto` with protox instead of protoc, so building
  the crate no longer needs protoc installed.

## [0.3.0] - 2026-10-02
### Added
- `SingleData.timestamp_ms`: optional Unix ms when the server took a live
  sample, set only for timestamped series.
- `MultiData.timestamps_ms`: Unix ms per history sample, index-aligned with
  `data`; empty for untimed series.

## [0.2.0] - 2026-07-20
### Added
- `SubscribeRequest` message wrapping `CoreAttrId` with new `UpdateMode` enum:
  `UPDATE_MODE_ON_CHANGE` (push only when value hash changed, previous behavior)
  or `UPDATE_MODE_ALWAYS` (push every poll cycle). `UPDATE_MODE_UNSPECIFIED`
  defaults to on-change.
- SPDX license identifier and copyright header.

### Changed
- **Breaking:** package renamed `uwm_messages` to `uwm.v1`.
- **Breaking:** all enums renumbered with `*_UNSPECIFIED = 0` zero value and
  values prefixed with enum name (`TEXT` is now `ATTRIBUTE_TYPE_TEXT`, etc.).
- **Breaking:** `ClientMessage.subscribe_request` type changed from `CoreAttrId`
  to `SubscribeRequest`.
- `ServerMessage` oneof renamed `response` to `message` (server-initiated pushes
  are not responses; field numbers unchanged).
- Adapted `build.rs` and `lib.rs` to new package name and file structure.

### Fixed
- Typos in comments (`signded`, `This messages serves`).
- Stray semicolon after `MultiData` oneof.

## [0.1.0] - 2026-02-18
- Initial release