//! `highlight <language>`: stdin as HTML on stdout.

use std::io::Read;

fn main() {
    let language = std::env::args().nth(1).expect("a language");
    let mut source = String::new();
    std::io::stdin().read_to_string(&mut source).unwrap();
    print!(
        "{}",
        arborium::Highlighter::new()
            .highlight(&language, &source)
            .unwrap()
    );
}
