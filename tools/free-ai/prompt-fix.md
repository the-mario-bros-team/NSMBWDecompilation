You are fixing ONE Rust function so it does exactly what its PowerPC listing does.

Function: {FUNCTION} at {ADDRESS}, in {FILE}.
Why it is broken: {REASON}.
The listing is in listing.txt (read-only). Each line is `address: word  instruction`.

Rules:
1. Change only {FUNCTION} and its doc comment. Do not touch any other function, import or file.
2. Every change must match an instruction in listing.txt. Put `// observed <address>: <instruction>` above it.
3. Look for these bugs first:
   - signed vs unsigned: lha/extsh/srawi are signed, lhz/srwi are unsigned (`as i16` vs `as u16`);
   - wrong register for an argument: r3, r4, r5... in order; floats in f1, f2...;
   - wrong offset: compare every `+0x..` in the Rust with the listing;
   - f32 vs f64: lfs/stfs/fmuls are f32, lfd/stfd/fmul are f64;
   - a flipped branch: beq vs bne, blt vs bge, bgt vs ble.
4. If you cannot find the bug, change nothing and reply only: SKIP: <one-line reason>.
   A skip is a good answer. A wrong fix is a bad one.
