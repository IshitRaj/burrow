# Changelog

## [Unreleased]

### Added
- `SETEX` command with automatic key expiration.
- Validation for expiration durations.
- Background cleanup thread that removes expired keys every second.