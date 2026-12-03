#![doc = include_str!("../README.md")]

mod checks;
mod command;
mod config;
mod head;
mod json;
mod manifest;
mod provider;
pub mod routes;
mod scripts;
mod service_worker;

pub use checks::{InvalidConfig, NoMaskableIcon};
pub use config::{Config, default_icons};
pub use manifest::{
    DisplayMode, DisplayOverride, FormFactor, IconPurpose, Manifest, ManifestIcon, Orientation, ParseValueError,
    Screenshot, Shortcut, TextDirection,
};
pub use provider::PwaServiceProvider;
pub use scripts::scripts;
