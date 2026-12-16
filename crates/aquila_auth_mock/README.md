## Aquila Auth Mock

[![Crates.io](https://img.shields.io/crates/v/aquila_auth_mock.svg)](https://crates.io/crates/aquila_auth_mock)
[![Downloads](https://img.shields.io/crates/d/aquila_auth_mock.svg)](https://crates.io/crates/aquila_auth_mock)
[![Docs](https://docs.rs/aquila_auth_mock/badge.svg)](https://docs.rs/aquila_auth_mock/)

A dummy authentication provider for development and testing.

**WARNING**: This provider allows ANY token to pass as a valid user with full admin permissions.

**DO NOT use this in production!!!**

### Usage

```rust
let auth = AllowAllAuth;
```

License: MIT OR Apache-2.0
