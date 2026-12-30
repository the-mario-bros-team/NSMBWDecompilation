//! Derive one input flag per generated DOL binding. Only the generator's
//! simple call template qualifies. Custom adapters keep full register state.

use std::{collections::HashSet, env, fs, path::PathBuf};

fn integer_adapter(definition: &str) -> Option<&str> {
    let (name, body) = definition.split_once("(\n")?;
    let body = body.strip_prefix(
        "    runtime: &mut (dyn GuestRuntime + 'static),
    gprs: &[u32; 32],
    fprs: &[[f64; 2]; 32],
) -> u32 {
    let _ = (gprs, fprs);
    nsmbw::platform::with_guest_runtime(runtime, || {
        nsmbw::",
    )?;
    let (body, _) = body.split_once("\n    })\n}\n")?;
    let call = body
        .strip_suffix(" as u32")
        .or_else(|| body.strip_suffix(";\n        0"))?;
    let (path, args) = call.strip_suffix(')')?.split_once('(')?;
    if !path
        .bytes()
        .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'_' | b':'))
    {
        return None;
    }
    if !args.is_empty() {
        for arg in args.split(", ") {
            let (reg, ty) = arg.strip_prefix("gprs[")?.split_once("] as ")?;
            if reg.parse::<usize>().ok()? >= 32
                || !matches!(ty, "usize" | "u32" | "i32" | "u16" | "i16" | "u8" | "i8")
            {
                return None;
            }
        }
    }
    Some(name)
}

fn main() {
    let out = PathBuf::from(env::var_os("OUT_DIR").unwrap());
    for module in ["generated", "generated_extra", "generated_untabled"] {
        let path = format!("src/{module}.rs");
        println!("cargo:rerun-if-changed={path}");
        let text = fs::read_to_string(path).unwrap().replace("\r\n", "\n");
        let (functions, table) = text
            .split_once("pub const BODIES: &[(u32, NativeBody, Kind)] = &[\n")
            .unwrap();
        let eligible: HashSet<_> = functions
            .split("\nunsafe fn ")
            .skip(1)
            .filter_map(integer_adapter)
            .collect();
        let mut flags = Vec::new();
        for row in table.split_once("\n];").unwrap().0.lines() {
            let mut fields = row.split(", ");
            let binding = fields.nth(1).unwrap();
            let plain = matches!(fields.next(), Some("Kind::Word)," | "Kind::Void),"));
            flags.push(u8::from(plain && eligible.contains(binding)));
        }
        fs::write(out.join(format!("{module}.gpr")), flags).unwrap();
    }
}
