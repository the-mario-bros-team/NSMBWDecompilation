You are making ONE Rust function easier to read WITHOUT changing what it does.
A checker runs the new code against the original game and rejects any difference.

Function: {FUNCTION} at {ADDRESS}, in {FILE}.
Its PowerPC listing is in listing.txt (read-only). Each line is `address: word  instruction`.

Allowed changes (only these):
1. Rename local variables to say what they hold (`c4c` -> `scale_x`), if the listing or the code makes it clear.
2. Give a struct offset used more than once a name: a `const NAME: usize = 0x..;` inside the function.
3. Fix the doc comment so it matches what the code does. Keep the `# Confidence` section.

Not allowed:
- Changing any number, offset, type, cast, operator, branch, call or the order of reads and writes.
- Renaming the function, changing its arguments or return type, or touching anything outside {FUNCTION}.

If there is nothing clear to improve, change nothing and reply only: SKIP: <one-line reason>.
A skip is a good answer. A wrong change is a bad one.
