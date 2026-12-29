//! Inputs that crashed, hung or corrupted the original grammars' scanners. Most are from the
//! tests of discord/arborium-rt, which found and fixed them. Each runs in a process of its own: a
//! crash in C ends the process.

use std::io::Write;
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

fn highlight(language: &str, source: &str) -> String {
    let mut child = Command::new(env!("CARGO_BIN_EXE_highlight"))
        .arg(language)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    let mut stdin = child.stdin.take().unwrap();
    let source = source.to_string();
    let writer = std::thread::spawn(move || stdin.write_all(source.as_bytes()));
    let (pid, started) = (child.id(), Instant::now());
    // Hangs were among the bugs.
    let (done, wait) = std::sync::mpsc::channel();
    std::thread::spawn(move || done.send(child.wait_with_output()));
    let Ok(out) = wait.recv_timeout(Duration::from_secs(60)) else {
        let _ = Command::new("kill").arg(pid.to_string()).status();
        panic!("{language}: still running after {:?}", started.elapsed());
    };
    let out = out.unwrap();
    let _ = writer.join();
    assert!(
        out.status.success(),
        "{language}: {}\n{}",
        out.status,
        String::from_utf8_lossy(&out.stderr)
    );
    String::from_utf8(out.stdout).unwrap()
}

/// The text of highlighted HTML: nothing is lost or added.
fn text(html: &str) -> String {
    let mut out = String::new();
    let mut tag = false;
    for c in html.chars() {
        match c {
            '<' => tag = true,
            '>' if tag => tag = false,
            c if !tag => out.push(c),
            _ => {}
        }
    }
    out.replace("&lt;", "<")
        .replace("&gt;", ">")
        .replace("&quot;", "\"")
        .replace("&#39;", "'")
        .replace("&amp;", "&")
}

fn check(language: &str, source: &str) -> String {
    let html = highlight(language, source);
    assert_eq!(text(&html), source.trim_end_matches('\n'), "{language}");
    html
}

fn nested(n: usize, line: impl Fn(usize) -> String) -> String {
    (0..n).map(line).collect()
}

fn pad(n: usize) -> String {
    " ".repeat(n)
}

#[test]
fn markdown() {
    for marker in ["> ", "- ", ">", "- > "] {
        check("markdown", &format!("{}x\n", marker.repeat(300)));
    }
    let q = "> ".repeat(300);
    let html = check("markdown", &format!("{q}x\n{q}y\n\n# Title\n"));
    assert!(
        html.ends_with("Title</a-tt>") || html.contains("Title"),
        "{html}"
    );
    let q = "> ".repeat(254);
    check(
        "markdown",
        &format!("{q}```js\n{q}code\n\n# Title\n\n```py\nx\n```\n"),
    );
    check("markdown", &format!("{q}para one\n{q}> x\n{q}===\n"));
    check("markdown", &format!("{q}para one\n- item\n\nafter\n"));
}

#[test]
fn perl() {
    for n in [82, 100, 300] {
        let (open, close) = ("qq{${\\ ".repeat(n), " }}".repeat(n));
        check("perl", &format!("my $x = {open}1{close};\nprint 1;\n"));
    }
    check("perl", "q #");
    check("perl", "my $x = q #comment");
}

#[test]
fn tlaplus() {
    let op = "/\\ ".repeat(400);
    check(
        "tlaplus",
        &format!("---- MODULE M ----\nop == {op}TRUE\nfoo == 1\n====\n"),
    );
}

#[test]
fn typst() {
    for (open, close) in [("#[", "]"), ("*_", ""), ("- ", ""), ("[", "]")] {
        let source = format!(
            "{}x{}\n= Heading\n*bold*\n",
            open.repeat(300),
            close.repeat(300)
        );
        check("typst", &source);
    }
    check("typst", &nested(400, |i| format!("{}- a\n", pad(i))));
}

#[test]
fn yaml() {
    let seq = "- ".repeat(260);
    check(
        "yaml",
        &format!("first: 1\nseq:\n  {seq}x\nkey: value\nother:\n  - a\n  - b: \"str\"\n"),
    );
    check("yaml", &nested(400, |i| format!("{}a:\n", pad(i))));
}

#[test]
fn python() {
    let blocks = |n| nested(n, |i| format!("{}if a:\n", pad(i)));
    check("python", &format!("{}{}'x'\n", blocks(512), pad(512)));
    let (body, rest) = (pad(520), pad(300));
    check(
        "python",
        &format!(
            "{}{body}pass\n{rest}x = 1\ndef f(x):\n    return 'y'\n",
            blocks(520)
        ),
    );
}

#[test]
fn ruby() {
    let long = "A".repeat(300);
    check("ruby", &format!("x = <<{long}\nfoo\n{long}\n"));
    check("ruby", &format!("y = \"a#{{ <<{long} }} b\"\nputs y\n"));
    let (open, close) = ("(".repeat(300), ")".repeat(300));
    check("ruby", &format!("x = %({open} #{{y}} {close})\nputs x\n"));
    let words: Vec<String> = (0..4).map(|i| format!("A{i}{}", "B".repeat(240))).collect();
    let starts: String = words.iter().map(|w| format!("<<{w}, ")).collect();
    let ends: String = words.iter().map(|w| format!("x\n{w}\n")).collect();
    check(
        "ruby",
        &format!("f({starts}{}1)\n{ends}", "\"#{".repeat(30)),
    );
}

#[test]
fn idris() {
    for n in [200, 300] {
        check(
            "idris",
            &format!("module M\nf : IO ()\nf = {}pure ()\n", "do ".repeat(n)),
        );
    }
}

#[test]
fn kotlin() {
    for n in [1024, 1100] {
        check(
            "kotlin",
            &format!("val x = {}\"/* x */\n", "\"${".repeat(n)),
        );
    }
}

#[test]
fn agda() {
    check(
        "agda",
        &format!("module M where\n{}x : Set\n", "private ".repeat(600)),
    );
    let modules = nested(600, |i| format!("{}module N{i} where\n", pad(i + 1)));
    check(
        "agda",
        &format!("module M where\n{modules}{}x : Set\ny : Set\n", pad(601)),
    );
}

#[test]
fn elm() {
    check("elm", "=let=\"\"\n s=[]in");
    let cases = nested(300, |i| {
        format!("{}case x of\n{}_ ->\n", pad(2 * i + 1), pad(2 * i + 2))
    });
    let source = format!(
        "module M exposing (..)\n\nf x =\n{cases}{}1\n\ng : Int\ng =\n    2\n",
        pad(602)
    );
    check("elm", &source);
}

#[test]
fn fsharp() {
    let deep = pad(300);
    check(
        "fsharp",
        &format!(
            "module M\n\nlet f x =\n{deep}let a = 1\n{deep}let b = \"s\"\n{deep}a\n\nlet g = \"t\"\n"
        ),
    );
    // Error recovery merges many stack versions, freed by recursion before.
    check(
        "fsharp",
        &format!("let C(=let=\n| \n{} | ", "\"            \n  \n".repeat(10)),
    );
}

#[test]
fn php() {
    check("php", "<?php\n$a = <<<X\nhi $b\nX;\n$c = <<<'Y'\n$no\nY;\n");
}

#[test]
fn swift() {
    let hashes = "#".repeat(300);
    check("swift", &format!("let a = {hashes}\"x\"{hashes}\n"));
}

#[test]
fn cobol() {
    for source in [
        "x",
        "",
        "       ",
        "       IDENTIFICATION DIVISION.\n       PROGRAM-ID. HI",
        "      *",
    ] {
        check("cobol", source);
    }
}

/// An empty span (here, the end of the `#let`) doesn't color what follows.
#[test]
fn empty_spans_color_nothing() {
    let html = check("typst", "#let a = 1\n\nPlain text.");
    assert!(html.ends_with("\n\nPlain text."), "{html}");
}

/// The grammar that stands in for the AGPL one.
#[test]
fn prolog() {
    let html = check(
        "prolog",
        "% a comment\nparent(tom, bob).\nold(X) :- parent(X, _), X \\= \"a\".\n",
    );
    assert!(html.contains("<a-c>% a comment</a-c>"), "{html}");
    assert!(html.matches("<a-").count() > 8, "{html}");
}

/// Their queries didn't match their grammars, so these languages counted as unsupported.
#[test]
fn perl_and_fsharp_are_highlighted() {
    let html = check(
        "perl",
        "my @a = $x->@*; # all of them\nprint \"$a[0]\\n\" if %h;\n",
    );
    assert!(
        html.contains("<a-k>my</a-k>") && html.contains("<a-c># all of them</a-c>"),
        "{html}"
    );
    let html = check(
        "fsharp",
        "let f (x: int) : string = // hi\n    match x with\n    | _ -> \"s\"\n",
    );
    assert!(
        html.contains("<a-k>let</a-k>") && html.contains("<a-t>int</a-t>"),
        "{html}"
    );
}

/// Every query compiles against its grammar. arborium only says "unsupported language" otherwise.
#[test]
fn queries_load() {
    use arborium::advanced::{CompiledGrammar, GrammarConfig};
    let mut errors = Vec::new();
    macro_rules! load {
        ($($lang:ident),*) => {$({
            let config = GrammarConfig {
                language: arborium::$lang::language().into(),
                highlights_query: arborium::$lang::HIGHLIGHTS_QUERY,
                injections_query: arborium::$lang::INJECTIONS_QUERY,
                locals_query: arborium::$lang::LOCALS_QUERY,
            };
            if let Err(e) = CompiledGrammar::new(config) {
                errors.push(format!("{}: {e:?}", stringify!($lang)));
            }
        })*};
    }
    load!(
        lang_agda,
        lang_cobol,
        lang_elm,
        lang_fsharp,
        lang_idris,
        lang_kotlin,
        lang_markdown,
        lang_perl,
        lang_php,
        lang_prolog,
        lang_python,
        lang_ruby,
        lang_swift,
        lang_tlaplus,
        lang_typst,
        lang_yaml
    );
    assert!(errors.is_empty(), "{}", errors.join("\n"));
}

/// Themes under licenses we can't pass on are left out; the others are all there.
#[test]
fn themes() {
    let names: Vec<String> = arborium::theme::builtin::all()
        .into_iter()
        .map(|t| t.name)
        .collect();
    assert_eq!(names.len(), 29, "{names:?}");
    for gone in ["EF Melissa Dark", "Evergarden Fall", "Monokai", "Zenburn"] {
        assert!(!names.iter().any(|n| n == gone), "{gone}");
    }
}
