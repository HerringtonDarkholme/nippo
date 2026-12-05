// Compiles the C shim that builds the function tables from the header
// `hd build` writes, so each table's contract hash always matches its trait.
fn main() {
    println!("cargo:rerun-if-changed=src/table.c");
    println!("cargo:rerun-if-changed=../include/nippo.h");
    cc::Build::new().file("src/table.c").include("../include").compile("nippo_table");
}
