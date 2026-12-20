//! Resona's engine: find the music app (Spotify, Apple Music), capture only
//! its audio, split it into tracks, encode and tag them. No UI code lives here.
//!
//! The roadmap and the reasoning behind each module are in `docs/PLAN.md`.

pub mod analysis;
pub mod encode;
pub mod error;
pub mod format;
mod http;
pub mod metadata;
pub mod problem;
pub mod provider;
pub mod recorder;
pub mod settings;
pub mod spotify;
pub mod update;

#[cfg(windows)]
pub mod audio_setup;
#[cfg(windows)]
pub mod capture;
#[cfg(windows)]
pub mod device_config;
#[cfg(windows)]
pub mod playback;
#[cfg(windows)]
pub mod routing;

pub use error::{Error, Result};
