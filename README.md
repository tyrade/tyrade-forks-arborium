# tyrade-forks-arborium

Patched copies of some [arborium](https://github.com/bearcove/arborium) crates, renamed and
published for [tyrade](https://github.com/tyrade/tyrade), which needs the changes in crates.io
releases. They are maintained as far as tyrade needs them.

What differs from arborium 2.18.2:

- **Crashes, hangs and out-of-bounds writes in grammars' scanners** are fixed (15 grammars), as is a
  stack overflow in the tree-sitter runtime. These are Discord's patches, from
  [arborium-rt](https://github.com/discord/arborium-rt).
- **Perl and F#** are highlighted. Their queries didn't match their grammars and never loaded.
- **Empty spans** no longer color the text after them (after every `#let` in Typst).
- **Prolog** uses an MIT-licensed grammar, [tree-sitter-prolog](https://crates.io/crates/tree-sitter-prolog),
  in place of one under the AGPL. There is no nginx, whose grammar is under the GPL.
- **Themes:** EF Melissa Dark, Evergarden Fall and Zenburn are left out, as they come from projects under
  the GPL or the EUPL, and so is Monokai, which has the colors of Monokai Pro, a proprietary theme.
- **Licenses:** each crate has its grammar's license file.

Use it in place of `arborium`. The library has the same name, and the other grammars still come
from arborium's own crates:

```toml
arborium = { package = "tyrade-forks-arborium", version = "0.1", features = ["lang-rust"] }
```

## Maintaining it

- **`upstream`** has the sources of the published crates, untouched: one commit per arborium release.
- **`main`** adds our manifests, licenses and tests, and one commit per change.

To take a release, import it on `upstream` and rebase, here with [jj](https://jj-vcs.github.io):

```sh
jj new upstream -m 'Import arborium 2.19.0'
for crate in crates/*; do
  rm -r "$crate" && mkdir "$crate"
  curl -sSfL "https://static.crates.io/crates/${crate#*/}/${crate#*/}-2.19.0.crate" |
    tar -xz -C "$crate" --strip-components 1
  (cd "$crate" && rm -rf Cargo.* .arborium-hash README.md LICENSE samples sample.* examples tests)
done
jj bookmark move upstream --to @
jj rebase -b main -o upstream
jj new main
```

Changes that arborium has by then show up as empty commits or conflicts; drop them. Compare the new
`arborium` manifest's languages with ours, run `cargo test`, and update the version above.

jj needs two settings in a new clone, for the size of the parsers and for rewriting `main`:

```sh
jj config set --repo snapshot.max-new-file-size 50MiB
jj config set --repo 'revset-aliases."immutable_heads()"' upstream
```

To send a change to arborium, whose repository is laid out differently:

```sh
git show <commit> -- crates/arborium-yaml |
  git -C ../arborium apply -p3 --directory langs/group-maple/yaml/def
```

To publish, bump `version` (and the `version`s next to it) in `Cargo.toml`, then `cargo publish
--workspace` and tag the commit. crates.io allows only a few new crate names at once, then one every
ten minutes; to go on after an error, add `--exclude` for the crates already published.

## Licenses

Each crate's `LICENSE*` files say who wrote what: the grammar's authors, arborium's (MIT OR
Apache-2.0) and Discord (MIT). The theme crate's `NOTICE-THEMES` has the themes' own licenses.
