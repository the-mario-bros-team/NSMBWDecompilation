//! Source-level Rust reconstruction of New SUPER MARIO BROS. Wii (SMNE01).
//!
//! Ghidra pseudocode lives under `work/ghidra/main-gb/export` as evidence; this
//! crate is the authoritative reconstruction.
//!
//! Start with `docs/READING_GUIDE.md`, then `boot::entry`, `runtime::os`, and
//! `engine::startup`. Range modules under `subsystems` are extraction staging;
//! see `docs/ORGANIZATION.md`.

#![no_std]
#![allow(dead_code, non_snake_case, non_camel_case_types, unused_variables, unused_mut)]

pub mod platform;
pub mod rel_fill;
pub mod rel_hand;
pub mod boot;
pub mod runtime;
pub mod engine;
pub mod rels;
pub mod render;
pub mod audio;
pub mod ui;
pub mod game;
pub mod resource;
pub mod subsystems;
pub mod actors;
pub mod bosses;
pub mod enemies;
pub mod framework;
pub mod game_data;
pub mod hud;
pub mod menus;
pub mod objects;
pub mod player;
pub mod scenes;
pub mod stage;
pub mod world_map;
