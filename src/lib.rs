//! # 🦅 Aquila
//! [![CI](https://github.com/NicoZweifel/aquila/actions/workflows/ci.yml/badge.svg)](https://github.com/NicoZweifel/aquila/actions/workflows/ci.yml)
//! [![License](https://img.shields.io/badge/license-MIT%2FApache-blue.svg)](https://github.com/NicoZweifel/aquila?tab=readme-ov-file#license)
//! [![Crates.io](https://img.shields.io/crates/v/aquila.svg)](https://crates.io/crates/aquila)
//! [![Downloads](https://img.shields.io/crates/d/aquila.svg)](https://crates.io/crates/aquila)
//! [![Docs](https://docs.rs/aquila/badge.svg)](https://docs.rs/aquila/)
//!
//! > *Your personal flying courier*
//!
//! A modular asset/build server with support for OAuth/CDNs/presigned URLs and multiple file backends, meant for serving game assets but could probably be used for other things too.
//!
//! > [!CAUTION]
//! > This package is in early development!
//!
//! ## What is this for?
//!
//! During game development a way to serve and preprocess assets remotely is often desired.
//! This can be either to fetch at build-time in a build environment or to serve them to your users at runtime,
//! leading to complex setups involving git LFS or Perforce and build servers or worse - manual swapping of files.
//!
//! This crate aims at simplifying this process by providing a simple server, a client and a cli that can be used to serve versioned assets.
//! At the moment, it supports:
//!
//! - Running compute jobs to preprocess assets or for literally anything else you can think of.
//! - Serve assets to your game clients (through presigned URLs or a CDN if you want to)
//! - Streaming uploads for large files
//! - Minting (read-only public) tokens
//! - Authenticate users (custom or OAuth, see [`aquila_auth_mock`](/crates/aquila_auth_mock) and [`aquila_auth_github`](/crates/aquila_auth_github))
//!
//! ## Security Notice
//!
//! This crate is in early development and should not be used in production yet. You are responsible for making sure your assets are safe and secure.
//! If you ship public read-only tokens to users, make sure you are aware of what that entails, e.g., how to invalidate and ship new ones in the case of abuse.
//!
//! > [!IMPORTANT]
//! > Make sure you vet any auth providers and OAuth applications and its permissions that you intend to use thoroughly before using them in production, e.g.
//! > verify that you have configured an organization or scopes in the oauth app/provider.
//!
//! ## Ecosystem
//!
//! The workspace is composed of modular crates, allowing you to pick and choose the components you need.
//!
//! ### Core & Integration
//!
//! | Crate | Description |
//! |-------|-------------|
//! | [`aquila_core`](./crates/aquila_core) | Shared types (`AssetManifest`) and traits (`StorageBackend`, `AuthProvider`) used across the ecosystem. |
//! | [`aquila_server`](./crates/aquila_server) | The Axum-based server implementation. Can be used as a library to build custom servers. |
//! | [`bevy_aquila`](./crates/bevy_aquila) | The Bevy plugin. Registers the `aquila://` asset source and handles downloading manifests/assets. |
//! | [`aquila_client`](./crates/aquila_client) | Async HTTP client library. Used by the CLI and other tools/plugins to interact with the server. |
//! | [`aquila_cli`](./crates/aquila_cli) | Command-line interface for uploading assets, publishing versions, and managing tokens. |
//!
//! ### Storage Backends
//!
//! | Crate | Description                                                                                               |
//! |-------|-----------------------------------------------------------------------------------------------------------|
//! | [`aquila_fs`](./crates/aquila_fs) | Local filesystem storage. Stores assets using atomic writes.                                       |
//! | [`aquila_s3`](./crates/aquila_s3) | AWS S3 storage backend using the official AWS SDK.                                                        |
//! | [`aquila_opendal`](./crates/aquila_opendal) | Backend for [Apache OpenDAL](https://opendal.apache.org/), supporting AWS S3, GCS, Azure and more. |
//!
//! ### Compute Backends
//!
//! | Crate | Description |
//! |-------|-------------|
//! | [`aquila_compute_docker`](./crates/aquila_compute_docker) | Local Docker compute backend for running containerized jobs via `bollard`. |
//! | [`aquila_compute_aws`](./crates/aquila_compute_aws) | AWS Batch compute backend with CloudWatch Logs streaming. |
//!
//! ### Authentication
//!
//! | Crate | Description |
//! |-------|-------------|
//! | [`aquila_auth_github`](./crates/aquila_auth_github) | OAuth2 provider for GitHub. Supports organization membership checks. |
//! | [`aquila_auth_mock`](./crates/aquila_auth_mock) | **Dev Only**. A mock provider that allows any token to pass with admin privileges. |
//!
//! ## Feature Flags
//!
//! | Feature | Description |
//! |---------|-------------|
//! | **`server`** | Includes the Axum-based server implementation (`aquila_server`). |
//! | **`client`** | Includes the HTTP/WebSocket client (`aquila_client`) for tooling. |
//! | **`fs`** | Storage backend for the local filesystem (`aquila_fs`). |
//! | **`s3`** | Storage backend for AWS S3 (`aquila_s3`). |
//! | **`opendal`** | Storage backend for OpenDAL (`aquila_opendal`). |
//! | **`docker`** | Compute backend for local Docker (`aquila_compute_docker`). |
//! | **`aws`** | Compute backend for AWS Batch (`aquila_compute_aws`). |
//! | **`github_auth`** | GitHub OAuth2 provider (`aquila_auth_github`). |
//! | **`mock_auth`** | Development authentication provider (`aquila_auth_mock`). |
//!
//! ## Examples
//!
//! ### Simple server
//!
//! ```sh
//! cargo run --example simple_server --features "server fs mock_auth"
//! ```
//!
//! ### Simple client
//!
//! Simple client (will publish v1.0 manifest and test.png)
//! ```sh
//! cargo run --example simple_client --features "client"
//! ```
//!
//! ### Bevy
//!
//! Bevy example (uses latest manifest and test.png)
//!
//! ```shell
//! cargo run --example bevy
//! ```
//!
//! ### Custom Server
//!
//! ```toml
//! [dependencies]
//! aquila = { version = "0.8", features = ["server", "fs", "mock_auth"] }
//! ```
//!
//! ```rust,no_run
//! use aquila::prelude::*;
//!
//! #[tokio::main]
//! async fn main() {
//!     let services = CoreServices {
//!         storage: FileSystemStorage::new("./assets"),
//!         auth: AllowAllAuth,
//!         jwt: NoJwtBackend,
//!         compute: NoComputeBackend,
//!         permissions: NoPermissionService,
//!     };
//!
//!     // Build
//!     let app = AquilaServer::default().build(services);
//!
//!     // Serve
//!     let listener = tokio::net::TcpListener::bind("0.0.0.0:3000").await.unwrap();
//!     axum::serve(listener, app).await.unwrap();
//! }
//! ```
//!
//! The rest of the examples use the [CLI](/crates/aquila_cli)
//!
//! > [!TIP]
//! > While not required, it's recommended to install the CLI to make usage easier.
//!
//! #### Install cli
//! crates.io:
//! ```bash
//! cargo install aquila_cli
//! ```
//! From source:
//! ```bash
//! cargo install --path crates/aquila_cli
//! ```
//!
//! ### AWS S3
//!
//! You need to set the `AWS_REGION`, `AWS_ACCESS_KEY_ID` and `AWS_SECRET_ACCESS_KEY` env vars and/or use the AWS cli (`aws configure`).
//!
//! Set the bucket name
//!
//! ```shell
//! set S3_BUCKET=...
//! ```
//! Run the server
//! ```shell
//! cargo run --example s3_server --features "server s3 mock_auth"
//! ```
//! Publish v1.0 manifest and test.png
//! ```shell
//! aquila publish ./assets --version "v1.0"
//! ```
//! #### Streaming
//! ```shell
//! aquila publish ./assets --version "v1.0" --stream
//! ```
//! #### Updating/Publishing old manifests
//! ```shell
//! aquila publish ./assets --version "v0.1" --no-latest
//! ```
//! #### Short args are supported, see --help or -h
//! ```shell
//! aquila publish ./assets -v "v1.0" -s -n
//! ```
//! Bevy example (uses latest manifest and test.png)
//!
//! ```shell
//! cargo run --example bevy
//! ```
//!
//! ### GitHub auth and JWT Minting (for read-only tokens)
//!
//! Generate & set JWT secret:
//!
//! You can use the CLI to generate a secret or provide your own:
//!
//! ```sh
//! aquila generate-secret
//! export AQUILA_JWT_SECRET=...
//! ```
//!
//! Create a [GitHub OAuth app](https://docs.github.com/en/apps/oauth-apps/building-oauth-apps/creating-an-oauth-app)
//!
//! The routes are configurable, you're going to have to make sure the callback route matches (in this case `/auth/callback`).
//!
//! Set the client id and secret env vars
//!
//! ```shell
//! SET GITHUB_CLIENT_ID=...
//! SET GITHUB_CLIENT_SECRET=...
//! ```
//!
//! Run the server
//!
//! ```sh
//! cargo run --example github_auth_server --features "server fs github_auth"
//!  ```
//!
//! You should now be able to log in using a second terminal:
//!
//! ```shell
//! aquila login
//! ```
//!
//! Now set the token that you get after you've been redirected back to the callback route:
//!
//! ```shell
//! set AQUILA_TOKEN=...
//! ```
//!
//! You should have full access now! To mint a read-only public token:
//!
//! ```sh
//! aquila mint "release-build-v1.0"
//! ```
//!
//! To publish all assets and a manifest:
//!
//! ```shell
//! aquila publish ./assets --version "v1.0"
//! ```
//! Bevy example (uses latest manifest and test.png)
//!
//! ```shell
//! cargo run --example bevy
//! ```
//!
//! ### CLI commands
//!
//! single file test
//! ```sh
//! aquila upload ./assets/test.png
//! ```
//!
//! publish manifest and assets
//! ```sh
//! aquila publish ./assets --version v1.0`
//! ```
//!
//! > [!Tip]
//! > Upload/publish commands support streaming with `--stream`.
//!
//! ### Bevy
//!
//! As shown above in the other examples, after publishing a manifest version, you can use the assets in bevy:
//!
//! ```sh
//! cargo run --example bevy
//! ```
//!
//! ### Server curl tests
//!
//! test manually
//!
//! upload
//! ```sh
//! curl -X POST --data-binary @./assets/test.png http://localhost:3000/assets
//! ```
//!
//! fetch
//! ```sh
//! curl http://localhost:3000/assets/{hash} --output test_down.png
//! ```
//!
//! ## Notes
//!
//! Using generics to be able to use native async traits and avoiding dyn + `async_trait` or `Box` etc.
//! I'd be willing to revisit this though if there's a better alternative.
//!
//! ## TODO
//!
//! - add some tests
//! - docker images, nix flakes (a simple server example should be enough)
//! - meta file support and other bevy asset reader functionality (folders)
//! - multiple scopes, not just read/write/admin
//! - I experimented with a VCSProvider trait to verify the version of the manifest against the VCS,
//!   but decided against it for now, but it definitely could be useful.
//!
//! ## License
//!
//! Dual-licensed:
//!
//! - MIT License ([LICENSE-MIT](LICENSE-MIT) or [http://opensource.org/licenses/MIT](http://opensource.org/licenses/MIT))
//! - Apache License, Version 2.0 ([LICENSE-Apache-2.0](LICENSE-Apache-2.0) or [http://www.apache.org/licenses/LICENSE-2.0](http://www.apache.org/licenses/LICENSE-2.0))

pub use aquila_core::*;

#[cfg(feature = "server")]
pub mod server {
    pub use aquila_server::*;
}

#[cfg(feature = "client")]
pub mod client {
    pub use aquila_client::*;
}

#[cfg(feature = "fs")]
pub mod fs {
    pub use aquila_fs::*;
}

#[cfg(feature = "mock_auth")]
pub mod auth_mock {
    pub use aquila_auth_mock::*;
}

#[cfg(feature = "s3")]
pub mod s3 {
    pub use aquila_s3::*;
}

#[cfg(feature = "opendal")]
pub mod opendal {
    pub use aquila_opendal::*;
}

#[cfg(feature = "github_auth")]
pub mod auth_github {
    pub use aquila_auth_github::*;
}

#[cfg(feature = "docker")]
pub mod docker {
    pub use aquila_compute_docker::*;
}

#[cfg(feature = "aws")]
pub mod aws {
    pub use aquila_compute_aws::*;
}

pub mod prelude {
    pub use aquila_core::prelude::*;

    #[cfg(feature = "server")]
    pub use aquila_server::prelude::*;

    #[cfg(feature = "client")]
    pub use aquila_client::AquilaClient;

    #[cfg(feature = "fs")]
    pub use aquila_fs::FileSystemStorage;

    #[cfg(feature = "mock_auth")]
    pub use aquila_auth_mock::AllowAllAuth;

    #[cfg(feature = "github_auth")]
    pub use aquila_auth_github::{GithubAuthProvider, GithubConfig};

    #[cfg(feature = "s3")]
    pub use aquila_s3::S3Storage;

    #[cfg(feature = "opendal")]
    pub use aquila_opendal::OpendalStorage;

    #[cfg(feature = "docker")]
    pub use aquila_compute_docker::DockerComputeBackend;

    #[cfg(feature = "aws")]
    pub use aquila_compute_aws::AwsBatchBackend;
}
