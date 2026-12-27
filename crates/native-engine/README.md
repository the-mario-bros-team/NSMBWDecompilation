# Native engine

`NativeEngine::boot` takes save bytes, a course unlock graph, and optional campaign rules. Register courses with `register_course`. Each course supplies its parsed stage, collision grid, spawn, goal regions, and optional Star Coin regions. The caller can also supply screen layouts, cue effects, and a decoded BRSTM stream.

Drive the controller by calling `tick` 60 times per second with menu commands or player inputs. Each successful call returns UI draw commands, the latest world frame when present, and 800 signed 16-bit stereo PCM frames at 48 kHz. While paused, the world frame stays visible and the audio and gameplay cursors stop. Persist the returned `committed_save` bytes on clear, game over, or quick save and pass them to `boot` to resume campaign progress.

`snapshot` captures an in-process checkpoint of the runtime, mixer, menu, and course catalog. Pass it to `from_snapshot` or `load_snapshot` to resume at the exact frame and audio cursor. Use the save bytes for persistence across process restarts.

Run the standalone tests with `cargo test --manifest-path crates/native-engine/Cargo.toml`.
