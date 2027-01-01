fn main() {
    let source = "upstream/ogws/nand_fs.c";
    println!("cargo:rerun-if-changed={source}");
    cc::Build::new().file(source).compile("ogws_nand_fs");
}
