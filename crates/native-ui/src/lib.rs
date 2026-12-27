#![forbid(unsafe_code)]

//! Renderer-neutral native layout, animation, screen-flow, and HUD support.
//! All coordinates and state live on the host; this crate never accesses Wii RAM.

pub mod accessibility;
pub mod animator;
pub mod debug_overlay;
pub mod hud;
pub mod keybinds;
pub mod layout_tree;
pub mod localized;
pub mod navigation;
pub mod screens;
pub mod settings;

pub use layout_tree::{Color, Point, Rect, UiFrame, UiQuad, UiText};
