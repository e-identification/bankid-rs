//! Crate for interacting with the BankID API.
//!
//! This crate includes tools for interacting with the BankID API v6.0.
//!
//! The crate support asynchronous paradigm with `async` and `await` by leveraging `reqwest` crate.
//!
//! ## Supported endpoints
//!
//! ### Authentication
//! Initiates an authentication order.
//!
//! ### Sign
//! Initiates an signing order.
//!
//! ### Phone authentication and phone sign
//! Initiates an authentication or signing order when the user is talking to the RP over the phone.
//!
//! ## Collect
//! Collects the result of a sign or auth order using the orderRef as reference. RP should keep on
//! calling collect every two seconds as long as status indicates pending. RP must abort if status
//! indicates failed. The user identity is returned when complete.
//!
//! ## Cancel
//! Cancels an ongoing sign or auth order. This is typically used if the user cancels the order
//! in your service or app.
//!
//! ```toml
//! [dependencies]
//! bankid = "0.5"
//! ```
//!
//! For the blocking client, disable the default features and enable `sync`:
//!
//! ```toml
//! [dependencies]
//! bankid = { version = "0.5", default-features = false, features = ["sync"] }
//! ```
//!
//! [`reqwest`](https://docs.rs/reqwest/#proxies) supports system proxies by
//! default. It reads the environment variables `HTTP_PROXY` and `HTTPS_PROXY`
//! environmental variables to set HTTP and HTTPS proxies, respectively.
//!
//!
//! ## Examples
//!
//! There are some available [examples](https://github.com/e-identification/bankid-rs/tree/master/examples).
//!
//!

pub mod client;
pub mod config;
pub mod error;
mod http;
pub mod model;
pub mod qr;
mod tls;
