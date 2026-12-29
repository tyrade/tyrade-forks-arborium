fn main() {
    println!("cargo:rerun-if-changed=grammar/src/parser.c");
    cc::Build::new()
        .include("grammar/src")
        .opt_level_str("z")
        .warnings(false)
        .file("grammar/src/parser.c")
        .compile("tree_sitter_prolog");
}
