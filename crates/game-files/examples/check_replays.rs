//! Reads every recording under an extracted disc's `DATA/files/Replay`.

use game_files::replay::Replay;

fn main() {
    let root = std::path::PathBuf::from(
        std::env::args()
            .nth(1)
            .expect("usage: check_replays <DATA/files>"),
    );
    let (mut files, mut records, mut with_rest, mut nonzero_rest, mut failures) = (0, 0, 0, 0, 0);
    for folder in ["otehon", "otakara", "title"] {
        for entry in std::fs::read_dir(root.join("Replay").join(folder))
            .expect("folder")
            .flatten()
        {
            files += 1;
            match Replay::parse(&std::fs::read(entry.path()).expect("read")) {
                Ok(replay) => {
                    records += replay.records.len();
                    with_rest += usize::from(!replay.rest.is_empty());
                    nonzero_rest += usize::from(replay.rest.iter().any(|&b| b != 0));
                }
                Err(e) => {
                    failures += 1;
                    println!("  {folder}/{:?}: {e}", entry.file_name());
                }
            }
        }
    }
    println!("{files} files, {records} records, {with_rest} with bytes after the end ({nonzero_rest} not zero), {failures} failures");
}
