New Super Mario Bros. Wii - Rust port

Double-click Play.cmd.

The first start builds the game program on this PC from the "source" folder
(10 to 40 minutes, needs the internet). It asks before installing anything it
is missing (Rust, the Visual Studio C++ build tools, CMake). Later starts go
straight to the game. It then asks once for your own extracted copy of the
game (the folder with "sys" and "files" in it). No game files are included.

The title bar shows, once a second, the frame rate and the share of the game's
function calls that are not yet run by the Rust rewrite. The rewrite runs on
the USA disc, revision 1; other discs run the original code.

The game runs at its own 60 frames a second (30 optional). No in-between
frames are drawn.

Keys: arrows move; X or Space jump; Z or left Shift run; B is the A button;
C or left Ctrl shake; Q/E tilt; Enter or Esc pause; F10 settings; F11 full
screen; F1 all keys.

Saves are in "saves", settings in "settings.toml".
