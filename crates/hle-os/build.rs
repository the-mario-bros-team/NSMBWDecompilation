fn main() {
    let sources = ["upstream/ogws/nand_fs.c", "upstream/ogws/wpad.c"];
    for source in sources {
        println!("cargo:rerun-if-changed={source}");
    }
    cc::Build::new().files(sources).compile("ogws");
}
