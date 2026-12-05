# railmap

Small library for key-value map based on pair of `Vec`s.

[Crate](https://crates.io/crates/railmap) | [Docs](https://docs.rs/railmap/latest/railmap/) | [Changelog](https://github.com/ProtoFN/railmap/blob/master/CHANGELOG.md) | [License](https://github.com/ProtoFN/railmap/blob/master/LICENSE.txt)

### How to use

```rs
let map = RailMap::new();

let value = map.entry(key).get_or_insert_with(|| init_value());
```
