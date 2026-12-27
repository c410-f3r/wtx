# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

## [0.54.0](https://github.com/c410-f3r/wtx/compare/wtx-v0.53.0...wtx-v0.54.0) - 2026-12-27

### Added

- [**breaking**] Add integer composed by 256 bits

### Other

- Merge pull request #631 from c410-f3r/misc
- [**breaking**] Improvements around FixedDecimal
- Merge pull request #629 from c410-f3r/misc

## [0.53.0](https://github.com/c410-f3r/wtx/compare/wtx-v0.52.1...wtx-v0.53.0) - 2026-12-22

### Added

- Add converting methods to FixedDecimal
- [**breaking**] Add support for decimal numbers
- [**breaking**] Remove KnownHeaderName
- [**breaking**] Add support for SMTP
- [**breaking**] Add support for ML-DSA
- [**breaking**] Add support for ODS files
- [**breaking**] Add support for ML-KEM
- [**breaking**] Add no-std executor
- [**breaking**] Add DynVector
- [**breaking**] Rework WebSocket
- Add affected rows for database records
- Allow RSA_PKCS1
- [**breaking**] Fix #559
- [**breaking**] Implement the decoding of form-data

### Other

- Fix doc deployment
- [**breaking**] Enable Kani tests in CI
- Fix CI
- Fix remaining ConnectionState occurrences
- Expose more postgres types
- Enable EKU server flag in clients
- Make SimplePool use Waiters
- Remove more CAs
- Update web certificates
- Update "zip"
- Fix deadlock when a remote peer gracefully closes the connection
- Make use of smaller vectors
- Fix typo
- Fix CI
- Implement the memfd_secret syscall
- Updates

## [0.52.1](https://github.com/c410-f3r/wtx/compare/wtx-v0.52.0...wtx-v0.52.1) - 2026-08-14

### Other

- Constify some methods

## [0.52.0](https://github.com/c410-f3r/wtx/compare/wtx-v0.51.1...wtx-v0.52.0) - 2026-08-10

### Other

- chore! Fix all BoringSSL tests [16/16]
- [**breaking**] Fix BoringSSL tests [15/N]
- Fix BoringSSL tests [14/N]
- Fix BoringSSL tests [13/N]
- Fix BoringSSL tests [12/N]
- Fix BoringSSL tests [11/N]

## [0.51.1](https://github.com/c410-f3r/wtx/compare/wtx-v0.51.0...wtx-v0.51.1) - 2026-07-31

### Other

- Merge pull request #586 from c410-f3r/misc
- Fix BoringSSL tests [10/N]

## [0.51.0](https://github.com/c410-f3r/wtx/compare/wtx-v0.50.0...wtx-v0.51.0) - 2026-07-30

### Other

- Fix BoringSSL tests [9/N]
- Fix BoringSSL tests [8/N]
- Fix exports
- Fix BoringSSL tests [7/N]
- Fix BoringSSL tests [6/N]
- [**breaking**] Fix BoringSSL tests [5/N]

## [0.50.0](https://github.com/c410-f3r/wtx/compare/wtx-v0.49.0...wtx-v0.50.0) - 2026-07-19

### Added

- [**breaking**] Score A+ in testssl

### Other

- Fix BoringSSL tests [4/N]
- Fix BoringSSL tests [3/N]
- Fix BoringSSL tests [2/N]
- Fix BoringSSL tests [1/N]
- Merge pull request #575 from c410-f3r/misc
- Remove OpenSSL

## [0.49.0](https://github.com/c410-f3r/wtx/compare/wtx-v0.48.1...wtx-v0.49.0) - 2026-07-12

### Added

- [**breaking**] Validate subject names in connectors

### Fixed

- Correctly select the key exchange algorithm

## [0.48.1](https://github.com/c410-f3r/wtx/compare/wtx-v0.48.0...wtx-v0.48.1) - 2026-07-10

### Other

- Merge pull request #568 from c410-f3r/misc
- Stop blocking the first thread in the main loop

## [0.48.0](https://github.com/c410-f3r/wtx/compare/wtx-v0.47.9...wtx-v0.48.0) - 2026-07-09

### Added

- [**breaking**] Functional TLS
- [**breaking**] Add native support for PKCS#8
- [**breaking**] Add the `futures` module
- [**breaking**] Let users pass the timestamp that verifies certificates
- [**breaking**] Remove the usage of SuffixPusher in decoders
- feat! Improve frameworks
- [**breaking**] TLS 1.3

### Other

- Fix the features of the examples
- Fix documentation
- Merge pull request #555 from c410-f3r/misc
- Fix more x509 tests
- Update x509-limbo

## [0.47.9](https://github.com/c410-f3r/wtx/compare/wtx-v0.47.8...wtx-v0.47.9) - 2026-06-06

### Added

- return path in websocket optioned server

### Other

- Fix CI

## [0.47.8](https://github.com/c410-f3r/wtx/compare/wtx-v0.47.7...wtx-v0.47.8) - 2026-06-06

### Other

- Merge pull request #549 from c410-f3r/misc
- Include `optioned-server` in `http-server-framework`

## [0.47.7](https://github.com/c410-f3r/wtx/compare/wtx-v0.47.6...wtx-v0.47.7) - 2026-06-05

### Other

- Use socket2

## [0.47.6](https://github.com/c410-f3r/wtx/compare/wtx-v0.47.5...wtx-v0.47.6) - 2026-06-05

### Other

- Merge pull request #545 from c410-f3r/misc
- Send 400 if WS upgrade fails

## [0.47.5](https://github.com/c410-f3r/wtx/compare/wtx-v0.47.4...wtx-v0.47.5) - 2026-06-05

### Other

- Type hint `req`

## [0.47.4](https://github.com/c410-f3r/wtx/compare/wtx-v0.47.3...wtx-v0.47.4) - 2026-06-05

### Added

- Improve Matcher

### Other

- Merge pull request #541 from c410-f3r/misc

## [0.47.3](https://github.com/c410-f3r/wtx/compare/wtx-v0.47.2...wtx-v0.47.3) - 2026-05-30

### Other

- Improve HTTP/2

## [0.47.2](https://github.com/c410-f3r/wtx/compare/wtx-v0.47.1...wtx-v0.47.2) - 2026-05-29

### Added

- add more ReqBuilder methods

## [0.47.1](https://github.com/c410-f3r/wtx/compare/wtx-v0.47.0...wtx-v0.47.1) - 2026-05-28

### Fixed

- byte arrays in pgsql

## [0.47.0](https://github.com/c410-f3r/wtx/compare/wtx-v0.46.1...wtx-v0.47.0) - 2026-05-28

### Added

- [**breaking**] Improve ASCII
- [**breaking**] Add CCADB anchors
- add `RadixTree`

### Other

- Update lints

## [0.46.1](https://github.com/c410-f3r/wtx/compare/wtx-v0.46.0...wtx-v0.46.1) - 2026-05-16

### Fixed

- Read whole ASN.1 bytes in params_oid

### Other

- Merge pull request #529 from c410-f3r/misc

## [0.46.0](https://github.com/c410-f3r/wtx/compare/wtx-v0.45.0...wtx-v0.46.0) - 2026-05-16

### Added

- [**breaking**] Use ASCII in optimization functions

### Fixed

- Bug in SerialNumber

## [0.45.0](https://github.com/c410-f3r/wtx/compare/wtx-v0.44.3...wtx-v0.45.0) - 2026-05-02

### Added

- [**breaking**] Allow the decoding and encoding of arbitrary collections

### Fixed

- Fix PgSQL types

## [0.44.3](https://github.com/c410-f3r/wtx/compare/wtx-v0.44.2...wtx-v0.44.3) - 2026-04-22

### Other

- Allow users to specify HTTP parameters

## [0.44.2](https://github.com/c410-f3r/wtx/compare/wtx-v0.44.1...wtx-v0.44.2) - 2026-04-21

### Other

- Initial automatic publishing
