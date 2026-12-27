//! The comma-separated tables: `WorldMap/*.arc` (map points and routes,
//! `src/engine/dsys.rs`; coin course order). Cells are bytes: the text in them
//! is Shift-JIS. (`HomeButton2/home.csv` is another format: [`crate::home`].)

/// Rows of cells. A cell in double quotes may hold commas; two quotes inside
/// one stand for a quote.
pub fn parse(data: &[u8]) -> Vec<Vec<Vec<u8>>> {
    let mut rows = Vec::new();
    let mut row = Vec::new();
    let mut cell = Vec::new();
    let mut quoted = false;
    let mut bytes = data.iter().copied().peekable();
    while let Some(b) = bytes.next() {
        match b {
            b'"' if quoted && bytes.peek() == Some(&b'"') => {
                cell.push(b'"');
                bytes.next();
            }
            b'"' => quoted = !quoted,
            b',' if !quoted => row.push(std::mem::take(&mut cell)),
            b'\r' if !quoted && bytes.peek() == Some(&b'\n') => {}
            b'\n' if !quoted => {
                row.push(std::mem::take(&mut cell));
                rows.push(std::mem::take(&mut row));
            }
            _ => cell.push(b),
        }
    }
    if !cell.is_empty() || !row.is_empty() {
        row.push(cell);
        rows.push(row);
    }
    rows
}

#[cfg(test)]
mod tests {
    #[test]
    fn quotes_and_line_ends() {
        let rows = super::parse(b"1,\"a,b\",\r\n\"say \"\"x\"\"\",\x93\xb9\nlast");
        let expect: [&[&[u8]]; 3] = [
            &[b"1", b"a,b", b""],
            &[b"say \"x\"", b"\x93\xb9"],
            &[b"last"],
        ];
        assert_eq!(
            rows,
            expect
                .map(|r| r.iter().map(|c| c.to_vec()).collect::<Vec<_>>())
                .to_vec()
        );
    }
}
