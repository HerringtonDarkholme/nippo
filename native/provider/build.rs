// Compiles the C shim that builds the function table from the header
// `hd build` writes, so the table's contract hash always matches the trait.
fn main() {
    println!("cargo:rerun-if-changed=src/table.c");
    println!("cargo:rerun-if-changed=../include/motion.h");
    cc::Build::new().file("src/table.c").include("../include").compile("motion_table");
}
