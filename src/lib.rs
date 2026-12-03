#![doc = include_str!("../README.md")]

mod config;
mod provider;
mod szamlazzhu;

pub use config::SzamlazzhuConfig;
pub use provider::SzamlazzhuServiceProvider;
pub use szamlazzhu::Szamlazzhu;

/// The Markdown guides under `docs/`, compiled as doctests. See `build.rs`.
#[cfg(doctest)]
mod guides {
    include!(concat!(env!("OUT_DIR"), "/guides.rs"));
}
