# 🦅 Aquila

[![CI](https://github.com/NicoZweifel/aquila/actions/workflows/ci.yml/badge.svg)](https://github.com/NicoZweifel/aquila/actions/workflows/ci.yml)
[![License](https://img.shields.io/badge/license-MIT%2FApache-blue.svg)](https://github.com/NicoZweifel/aquila?tab=readme-ov-file#license)
[![Crates.io](https://img.shields.io/crates/v/aquila.svg)](https://crates.io/crates/aquila)
[![Downloads](https://img.shields.io/crates/d/aquila.svg)](https://crates.io/crates/aquila)
[![Docs](https://docs.rs/aquila/badge.svg)](https://docs.rs/aquila/)

> _Your personal flying courier_

A modular asset/build server with support for OAuth/CDNs/presigned URLs and multiple file backends, meant for serving game assets but could probably be used for other things too.

> [!CAUTION]
> This package is in early development!

## What is this for?

During game development a way to serve and preprocess assets remotely is often desired.
This can be either to fetch at build-time in a build environment or to serve them to your users at runtime,
leading to complex setups involving git LFS or Perforce and build servers or worse - manual swapping of files.

This crate aims at simplifying this process by providing a simple server, a client and a cli that can be used to serve versioned assets.
At the moment, it supports:

- Publish assets and manifests to a server
- Running compute jobs (Docker or AWS Batch) to preprocess assets or for literally anything else you can think of
- Serve assets to your game clients (through presigned URLs or a CDN if you want to)
- Streaming uploads for large files
- Minting scoped (e.g. read-only public) JWT tokens
- Authenticate users (custom or OAuth, see [`aquila_auth_mock`](./crates/aquila_auth_mock) and [`aquila_auth_github`](./crates/aquila_auth_github))

## Security Notice

This crate is in early development and should not be used in production yet. You are responsible for making sure your assets are safe and secure.
If you ship public read-only tokens to users, make sure you are aware of what that entails, e.g., how to invalidate and ship new ones in the case of abuse.

> [!IMPORTANT]
> Make sure you vet any auth providers and OAuth applications and its permissions that you intend to use thoroughly before using them in production, e.g.
> verify that you have configured an organization or scopes in the oauth app/provider.

## Ecosystem

The workspace is composed of modular crates, allowing you to pick and choose the components you need.

### Core & Integration

| Crate                                     | Description                                                                                                                                                                |
| ----------------------------------------- | -------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| [`aquila_core`](./crates/aquila_core)     | Shared types (`AssetManifest`, `JobRequest`) and traits (`StorageBackend`, `AuthProvider`, `ComputeBackend`, `JwtBackend`, `PermissionService`) used across the ecosystem. |
| [`aquila_server`](./crates/aquila_server) | The Axum-based server implementation. Can be used as a library to build custom servers.                                                                                    |
| [`bevy_aquila`](./crates/bevy_aquila)     | The Bevy plugin. Registers the `aquila://` asset source and handles downloading manifests/assets.                                                                          |
| [`aquila_client`](./crates/aquila_client) | Async HTTP/WebSocket client library. Used by the CLI and other tools/plugins to interact with the server.                                                                  |
| [`aquila_cli`](./crates/aquila_cli)       | Command-line interface for uploading assets, publishing versions, running compute jobs, and managing tokens.                                                               |

### Storage Backends

| Crate                                       | Description                                                                                        |
| ------------------------------------------- | -------------------------------------------------------------------------------------------------- |
| [`aquila_fs`](./crates/aquila_fs)           | Local filesystem storage. Stores assets using atomic writes.                                       |
| [`aquila_s3`](./crates/aquila_s3)           | AWS S3 storage backend using the official AWS SDK.                                                 |
| [`aquila_opendal`](./crates/aquila_opendal) | Backend for [Apache OpenDAL](https://opendal.apache.org/), supporting AWS S3, GCS, Azure and more. |

### Compute Backends

| Crate                                                     | Description                                                                |
| --------------------------------------------------------- | -------------------------------------------------------------------------- |
| [`aquila_compute_docker`](./crates/aquila_compute_docker) | Local Docker compute backend for running containerized jobs via `bollard`. |
| [`aquila_compute_aws`](./crates/aquila_compute_aws)       | AWS Batch compute backend with CloudWatch Logs streaming.                  |

### Authentication

| Crate                                               | Description                                                                        |
| --------------------------------------------------- | ---------------------------------------------------------------------------------- |
| [`aquila_auth_github`](./crates/aquila_auth_github) | OAuth2 provider for GitHub. Supports organization membership checks.               |
| [`aquila_auth_mock`](./crates/aquila_auth_mock)     | **Dev Only**. A mock provider that allows any token to pass with admin privileges. |

## Feature Flags

| Feature           | Description                                                       |
| ----------------- | ----------------------------------------------------------------- |
| **`server`**      | Includes the Axum-based server implementation (`aquila_server`).  |
| **`client`**      | Includes the HTTP/WebSocket client (`aquila_client`) for tooling. |
| **`fs`**          | Storage backend for the local filesystem (`aquila_fs`).           |
| **`s3`**          | Storage backend for AWS S3 (`aquila_s3`).                         |
| **`opendal`**     | Storage backend for OpenDAL (`aquila_opendal`).                   |
| **`docker`**      | Compute backend for local Docker (`aquila_compute_docker`).       |
| **`aws`**         | Compute backend for AWS Batch (`aquila_compute_aws`).             |
| **`github_auth`** | GitHub OAuth2 provider (`aquila_auth_github`).                    |
| **`mock_auth`**   | Development authentication provider (`aquila_auth_mock`).         |

## Examples

### Simple server

```sh
cargo run --example simple_server --features "server fs mock_auth"
```

### Simple client

Simple client (will publish `v1.0` manifest and `test.png`):

```sh
cargo run --example simple_client --features "client"
```

### Bevy

Bevy example (uses latest manifest and `test.png`):

```sh
cargo run --example bevy
```

### Custom Server

```toml
[dependencies]
aquila = { version = "0.8", features = ["server", "fs", "mock_auth"] }
```

```rust
use aquila::prelude::*;

#[tokio::main]
async fn main() {
    let services = CoreServices {
        storage: FileSystemStorage::new("./assets"),
        auth: AllowAllAuth,
        jwt: NoJwtBackend,
        compute: NoComputeBackend,
        permissions: NoPermissionService,
    };

    // Build
    let app = AquilaServer::default().build(services);

    // Serve
    let listener = tokio::net::TcpListener::bind("0.0.0.0:3000").await.unwrap();
    axum::serve(listener, app).await.unwrap();
}
```

The rest of the examples use the [CLI](./crates/aquila_cli).

> [!TIP]
> While not required, it's recommended to install the CLI to make usage easier.

### Install CLI

From crates.io:

```sh
cargo install aquila_cli
```

From source:

```sh
cargo install --path crates/aquila_cli
```

### AWS S3

You need to set the `AWS_REGION`, `AWS_ACCESS_KEY_ID` and `AWS_SECRET_ACCESS_KEY` env vars and/or use the AWS CLI (`aws configure`).

Set the bucket name:

```sh
export S3_BUCKET=...
```

Run the server:

```sh
cargo run --example s3_server --features "server s3 mock_auth"
```

Publish `v1.0` manifest and `test.png`:

```sh
aquila publish ./assets --version "v1.0"
```

#### Streaming

```sh
aquila publish ./assets --version "v1.0" --stream
```

#### Updating/Publishing old manifests

```sh
aquila publish ./assets --version "v0.1" --no-latest
```

#### Short args are supported (see `--help` or `-h`)

```sh
aquila publish ./assets -v "v1.0" -s -n
```

### OpenDAL

```sh
cargo run --example opendal_server --features "server opendal mock_auth"
```

### Compute Backends (Docker & AWS Batch)

Local Docker compute server:

```sh
cargo run --example docker_server --features "server fs mock_auth docker"
```

AWS Batch + S3 compute server (requires `S3_BUCKET`, `BATCH_QUEUE`, `BATCH_JOB_DEF` and AWS credentials):

```sh
cargo run --example aws_server --features "server s3 aws mock_auth"
```

Run and stream logs from a job via the CLI:

```sh
aquila job run --img alpine --attach -- echo "hello from aquila"
```

### GitHub Auth and JWT Minting (for read-only tokens)

Generate & set JWT secret (you can use the CLI to generate a secret or provide your own):

```sh
aquila generate-secret
export AQUILA_JWT_SECRET=...
```

Create a [GitHub OAuth app](https://docs.github.com/en/apps/oauth-apps/building-oauth-apps/creating-an-oauth-app).
The routes are configurable; make sure the callback route matches (by default `/auth/callback`).

Set the client ID and secret env vars (and optionally `AQUILA_GITHUB_ORG` to restrict access to a GitHub organization):

```sh
export GITHUB_CLIENT_ID=...
export GITHUB_CLIENT_SECRET=...
```

Run the server:

```sh
cargo run --example github_auth_server --features "server fs github_auth"
```

You should now be able to log in using a second terminal:

```sh
aquila login
```

Set the token you receive after being redirected back to the callback route:

```sh
export AQUILA_TOKEN=...
```

You should have full access now! To mint a read-only public token:

```sh
aquila mint "release-build-v1.0"
```

To publish all assets and a manifest:

```sh
aquila publish ./assets --version "v1.0"
```

### CLI Commands

Single file upload:

```sh
aquila upload ./assets/test.png
```

Publish manifest and assets:

```sh
aquila publish ./assets --version v1.0
```

Download an asset or inspect a manifest:

```sh
aquila manifest v1.0
aquila download <hash> --output ./test_down.png
```

Manage compute jobs:

```sh
aquila job run --img <image> --attach -- <cmd...>
aquila job attach <id>
aquila job logs <id>
aquila job status <id>
aquila job stop <id>
```

> [!TIP]
> Upload/publish commands support streaming with `--stream`.

### Server curl tests

Upload:

```sh
curl -X POST --data-binary @./assets/test.png http://localhost:3000/assets
```

Fetch:

```sh
curl http://localhost:3000/assets/{hash} --output test_down.png
```

## Contributing

Pull requests and commits follow [Conventional Commits](https://www.conventionalcommits.org/) (enforced in CI and used by [`release-plz`](https://release-plz.dev/) for automatic versioning and changelog generation).

### Development

Local CI tasks are managed with [`cargo-make`](https://github.com/sagiegurari/cargo-make), [`cargo-nextest`](https://nexte.st/), and [`dprint`](https://dprint.dev/) (see [`Makefile.toml`](./Makefile.toml)):

```sh
cargo install cargo-make cargo-nextest dprint
```

| Command                | Description                                                                   |
| ---------------------- | ----------------------------------------------------------------------------- |
| `cargo make ci`        | Run the full local CI suite (`fmt-check`, `lint`, `docs`, `examples`, `test`) |
| `cargo make fmt`       | Format Rust, JSON, TOML, YAML, and Markdown files                             |
| `cargo make fmt-check` | Check formatting for all supported files                                      |
| `cargo make lint`      | Run Clippy across the workspace                                               |
| `cargo make docs`      | Build workspace documentation                                                 |
| `cargo make examples`  | Check all workspace examples                                                  |
| `cargo make test`      | Run tests with `cargo-nextest`                                                |

## Notes

Using generics to be able to use native async traits and avoiding `dyn` + `async_trait` or `Box` etc.
I'd be willing to revisit this though if there's a better alternative.

## TODO

- expand test coverage
- docker images, nix flakes (a simple server example should be enough)
- meta file support and other bevy asset related functionality
- I experimented with a `VCSProvider` trait to verify the version of the manifest against the VCS,
  but decided against it for now, but it definitely could be useful.
- make tokio optional in the client/bevy_plugin or investigate if the additional runtime causes issues,
  it might be fine for strictly loading assets, but that depends on the use-case to some extent.

## License

Dual-licensed:

- MIT License ([LICENSE-MIT](LICENSE-MIT) or [http://opensource.org/licenses/MIT](http://opensource.org/licenses/MIT))
- Apache License, Version 2.0 ([LICENSE-Apache-2.0](LICENSE-Apache-2.0) or [http://www.apache.org/licenses/LICENSE-2.0](http://www.apache.org/licenses/LICENSE-2.0))

License: MIT OR Apache-2.0
