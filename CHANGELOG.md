# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [0.1.0] - 2026-12-24

### Added

- Initial crates.io release.
- Pure Subleq machine (`subleq`): one-instruction interpreter with
  standard `mem[B] -= mem[A]; branch if <= 0` semantics.
- Typed block pointers (`block`): Memory/Cell/Port references.
- Scaling context (`scaling`): resolves any BlockRef to a unified block.
- Subleq-backed Quilt cell (`cell`): runs Quilt opcodes as Subleq programs.
- Port registry (`port`): cross-quilt call surface.
- 11 Quilt opcodes compiled to Subleq (`quilt_as_subleq`): BIND, LINK,
  EFFECT, VIEW, TICK, FORGET, PROOF, ROUTE, CRDT, WORLD, TIME.
- 23 unit tests, 3 examples, 1 doctest.
- Zero external dependencies.

[0.1.0]: https://github.com/SuperInstance/quilt-subleq/releases/tag/v0.1.0
