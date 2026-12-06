[![Continuous Integration](https://github.com/e-identification/bankid-rs/workflows/test/badge.svg)](https://github.com/e-identification/bankid-rs/actions)
[![License](https://img.shields.io/github/license/e-identification/bankid-rs)](https://github.com/e-identification/bankid-rs/blob/master/LICENSE)
[![Crates.io](https://img.shields.io/crates/v/bankid.svg)](https://crates.io/crates/bankid)
[![Docs](https://docs.rs/bankid/badge.svg)](https://docs.rs/bankid/)

# BankID-rs

BankID-rs is a BankID SDK. It supports the v6.0 auth, sign, phone auth, phone sign, collect and cancel endpoints. The payment endpoints are not supported yet.

To learn how to use BankID-rs, please refer to the [documentation](https://docs.rs/bankid/). There are some [examples that may be useful](./examples) as well.

## Changelog

Please see the [releases](https://github.com/e-identification/bankid-rs/releases) for a release history and indications on how to upgrade from one version to another.

## Contributing

If you find any problems or have suggestions about this crate, please submit an issue. Moreover, any pull request, code review and feedback are welcome.

### Code Guide

We use GitHub Actions to make sure the codebase is consistent (`cargo +nightly fmt`) and continuously tested (`cargo test`). We try to keep comments at a maximum of 120 characters of length and code at 120.

## Building

BankID-rs uses [`maybe_async`](https://docs.rs/maybe-async/latest/maybe_async/) to switch between async and blocking clients, which is triggered inside `Cargo.toml`. So that must be taken into account when building `bankid`. Read the Configuration section in the docs for more information about how to build, and more.

```sh
$ cargo build
```

`bankid` is also available as a blocking client

```sh
$ cargo build --no-default-features --features sync
```

```toml
[dependencies]
bankid = { version = "0.5", default-features = false, features = ["sync"] }
```

## License

[MIT](./LICENSE)
