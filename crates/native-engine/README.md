# Native engine

`NativeEngine::boot` takes save bytes, a course unlock graph, and optional campaign rules. Register courses with `register_course`. Each course supplies its parsed stage, collision grid, spawn, goal regions, and optional Star Coin regions. The caller can also supply screen layouts, cue effects, and a decoded BRSTM stream.

Drive the controller by calling `tick` 60 times per second with menu commands or player inputs. Each successful call returns UI draw commands, the latest world frame when present, and 800 signed 16-bit stereo PCM frames at 48 kHz. While paused, the world frame stays visible and the audio and gameplay cursors stop. Persist the returned `committed_save` bytes on clear, game over, or quick save and pass them to `boot` to resume campaign progress.

`snapshot` captures an in-process checkpoint of the runtime, mixer, menu, and course catalog. Pass it to `from_snapshot` or `load_snapshot` to resume at the exact frame and audio cursor. Use the save bytes for persistence across process restarts.

## Software rendering and import

Create a reusable `rasterizer::Framebuffer` with `Resolution::R640x360`, `R854x480`, or `R1280x720`. Call `render(&frame)` after a tick. `rgba()` returns tightly packed pixels in row order, `pixel_digest()` hashes those bytes, and `write_png` and `write_ppm` accept any `std::io::Write`. The renderer uses procedural markers, a bitmap font, and no texture assets.

For an authored course, call `retail_bridge::CourseArchive::parse` with the archive bytes and `register` with the desired file, entrance, tilesets, grid dimensions, and gameplay rules. Registration expands the chosen collision layer and retains the visible placement layers. The selected entrance determines the starting zone and spawn. `retail_bridge::boot_from_save` validates the save image and highlights the header-selected slot.

Run the standalone tests with `cargo test --manifest-path crates/native-engine/Cargo.toml`.
