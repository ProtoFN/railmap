# Changelog

Another changelog header.

## [Unreleased]

## [0.3.4] - 2026-12-10

### Changed

- Make sort in `FromIterator` unstable.

## [0.3.3] - 2026-12-08

### Fixed

- Fix `Sized` for borrowed gets.

## [0.3.2] - 2026-12-08

### Changed

- Rewrite `get` and `get_mut` in `RailMap` to support `Borrow`.

### Fixed

- Fix `Index` and `IndexMut` impls.
- Fix outdated readme.

## [0.3.1] - 2026-12-08

### Added

- Add `FromIterator` impl.

## [0.3.0] - 2026-12-08

### Added

- Add `Index` and `IndexMut` impls.
- Add `exists` and `key` functions for `Entry`.
- Add `slice` and `slice_mut` to `RailMap`.

### Changed

- Split `Entry::get` to `get` and `get_mut`.

## [0.2.0] - 2026-12-05

### Added

- Add `README.md`.
- Add more `Entry` functions.

### Changed

- Change license to `Zlib`.
- Pass `&K` to closure in `Entry::or_insert_with`.

## [0.1.3] - 2026-12-01

### Added

- Add `clear()`.

## [0.1.2] - 2026-11-26

### Changed

- Improve entry layout.

## [0.1.1] - 2026-11-26

### Changed

- Store key in entry in successful cases.

## [0.1.0] - 2026-11-26

### Added

- Add `railmap`.

[0.3.4]: https://github.com/ProtoFN/railmap/releases/tag/v0.3.4
[0.3.3]: https://github.com/ProtoFN/railmap/releases/tag/v0.3.3
[0.3.2]: https://github.com/ProtoFN/railmap/releases/tag/v0.3.2
[0.3.1]: https://github.com/ProtoFN/railmap/releases/tag/v0.3.1
[0.3.0]: https://github.com/ProtoFN/railmap/releases/tag/v0.3.0
[0.2.0]: https://github.com/ProtoFN/railmap/releases/tag/v0.2.0
[0.1.3]: https://github.com/ProtoFN/railmap/releases/tag/v0.1.3
[0.1.2]: https://github.com/ProtoFN/railmap/releases/tag/v0.1.2
[0.1.1]: https://github.com/ProtoFN/railmap/releases/tag/v0.1.1
[0.1.0]: https://github.com/ProtoFN/railmap/releases/tag/v0.1.0
[@ProtoFN]: https://github.com/ProtoFN
