![Laravel Rust Tawk To](banners/laravel-rust-tawk-to.png)

# Laravel Rust Tawk To

[![Release](https://img.shields.io/github/v/release/jeffersongoncalves/laravel-rust-tawk-to?style=flat-square)](https://github.com/jeffersongoncalves/laravel-rust-tawk-to/releases)
[![Tests](https://img.shields.io/github/actions/workflow/status/jeffersongoncalves/laravel-rust-tawk-to/tests.yml?branch=main&label=tests&style=flat-square)](https://github.com/jeffersongoncalves/laravel-rust-tawk-to/actions/workflows/tests.yml)
[![License](https://img.shields.io/github/license/jeffersongoncalves/laravel-rust-tawk-to?style=flat-square)](LICENSE.md)

[Tawk.to live chat](https://www.tawk.to) for [Laravel for Rust](https://laravel.com/rust), with its settings stored in the database: change them without a deploy.

Rust port of [jeffersongoncalves/laravel-tawk-to](https://github.com/jeffersongoncalves/laravel-tawk-to). The settings live in the same `settings` rows (group `tawk_to`), through [laravel-rust-settings](https://github.com/jeffersongoncalves/laravel-rust-settings), so a PHP app and a Rust app can share them.

> Laravel for Rust is in beta (0.x). This crate follows it and may break with it until 1.0.

## Installation

```toml
[dependencies]
jeffersongoncalves-laravel-rust-tawk-to = "0.1"
jeffersongoncalves-laravel-rust-settings = "0.1"
```

Register the settings provider (it creates the `settings` table):

```rust
providers.add(laravel_rust_settings::SettingsServiceProvider);
```

## Usage

```rust
use laravel_rust_tawk_to::{TawkToSettings, Visitor};

laravel_rust_settings::save(&TawkToSettings {
    property_id: Some("0123456789abcdef01234567".into()),
    ..TawkToSettings::default()
})
.await?;

// in your layout, with the signed-in user (or None)
let visitor = Visitor { name: Some(user.name.clone()), email: Some(user.email.clone()) };
let chat = laravel_rust_tawk_to::render(Some(&visitor)).await?;
```

`render` adds the request's CSP nonce (`laravel::view::csp_nonce()`, set by [laravel-rust-security-headers](https://github.com/jeffersongoncalves/laravel-rust-security-headers)). `script(&settings, visitor, nonce)` renders from given settings.

## Settings

| Setting | Default | Meaning |
|---|---|---|
| `property_id` | `None` | Tawk.to property ID (24 hex characters). Anything else renders nothing. |
| `widget_id` | `"default"` | Widget ID from the embed code. |
| `identify_users` | `false` | Send the visitor you pass to `render` (name, email) to the chat. |
| `only_when_open` | `false` | Used by the PHP app with laravel-open-hours. Not ported: the Rust crate always renders. |

Missing rows read as the defaults above (the PHP settings migration's values).

## Errors

`render` fails when the settings can't be read.

## Testing

```bash
cargo test
```

## License

The MIT License (MIT). See [LICENSE](LICENSE.md).
