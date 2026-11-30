//! `{{project-name}}` lib
#![deny(missing_docs)]
#![warn(clippy::all, clippy::pedantic, clippy::nursery, clippy::cargo)]
#![allow(clippy::use_self)]
#![allow(clippy::cargo_common_metadata)] // Remove once `keywords` and `categories` are set in Cargo.toml

#![cfg_attr(
    feature = "document-features",
    cfg_attr(doc, doc =::document_features::document_features!())
)]
