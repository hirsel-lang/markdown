# Speed against cmark

`workload.json` is a `hirsel-perf` workload. It parses and renders five documents to HTML
with this package and with [cmark](https://github.com/commonmark/cmark) 0.31.1, which setup
fetches at a pinned commit and builds with `gcc -O3 -march=x86-64-v3`. Both read the same
files, and a row counts only if both report the same output length and hash.

| Row | Document |
| --- | --- |
| `markdown-spec` | The CommonMark specification, four times over |
| `markdown-prose` | One paragraph of 4,000 lines, each with emphasis and a link |
| `markdown-short_lines` | One paragraph of 200,000 one-letter lines |
| `markdown-lazy` | The same lines continuing a block quote |
| `markdown-crlf` | The same lines ending in CRLF |

With the `hirsel-perf` bundle, on an idle Linux machine:

```sh
./run --prepare --workload PATH/bench --rows markdown
./run --measure --workload PATH/bench --rows markdown
```

`hirsel/` measures a published revision of this package. The runner copies its
manifest and lock to a standalone directory so it can resolve that revision
independently of the surrounding workspace.

To measure another revision, copy `hirsel/` outside the repository. Rename
`pinned.hdata` and `pinned.lock` to `hirsel.hdata` and `hirsel.lock`.
Run `hirsel add "git+https://github.com/hirsel-lang/markdown#REV"` there,
then copy both files back under their original names.

# Parity with pulldown-cmark

`parity/` compares the `Gfm` dialect with
[pulldown-cmark](https://github.com/pulldown-cmark/pulldown-cmark) 0.13.0
(`f17d98ae9e7ef9c3be601fcb1c9fbd536d3cb873`) and times both. `main.hirsel` and `peer.rs` have
the same modes:

- `--oracle` prints each document's HTML and events, then the SHA-256 of all of them. The HTML is
  from `markdown.html` and the events from `markdown.events`. It fails if `markdown.each_event`
  or `markdown.render` gives anything else.
- `--bench-parse` times parsing and reading every event, here through `markdown.each_event`. Both
  sides print the number of content bytes in the events, which must be equal.
- `--bench-html` times parsing and rendering, here through `markdown.html`, and prints the
  SHA-256 of the HTML untimed.

Both load every document before the clock starts, and run on one thread. `main.hirsel` alone also
has `--bench-events`, which times `markdown.parse` and `markdown.events`, and `--bench-tree`,
which times `markdown.parse`.

| Set | Documents | SHA-256 of the source | SHA-256 of the HTML |
| --- | --- | --- | --- |
| `site.sha256` | 210, 4,307,243 bytes | `dcf91e223cde33a95369fde844a8cd255db5a890c94dec497273675ca138593f` | `8bbc424d48a8b9b0d89242e061c68b7bd6c73c60b4b15bb7cff0490376bb0bd6` |
| `adversarial.sha256` | 64 | `cfeb8023a3eeb1bae215e5a1195ad748213cd5a6bb91b35585bb039b19f23643` | `b0cb4d42db21e0ca2692f01a2eb8222ee9ffb3fdb77f5fed651f2c1a35859ba1` |

The first set is every `.md` file of `hirsel-lang/site` at
`fb531ec9f387f4701c9ea9902756fe304daeddfa`, front matter included. The second is
`adversarial/` and 16 files of the first. Each manifest gives the documents in order.

Put the site's files and `adversarial/` in one directory `in`, and the paths of a manifest in
`in/site.list` (`cut -c67- site.sha256`). Build `peer.rs` as an example of pulldown-cmark:

```sh
RUSTFLAGS='-C target-cpu=x86-64-v3 -C opt-level=3' cargo build --release --locked -p pulldown-cmark --example parity
target/release/examples/parity --oracle in/site.list in > peer.out
hirsel build bench/parity --release --local --dir in --grant Stdout --grant Clock --grant Args -o ours
./ours --oracle site.list > ours.out
cmp peer.out ours.out
```

The events leave out the paragraphs of tight lists, which pulldown-cmark does not report, and
join adjacent text. Source spans are not compared.

`Gfm` does not follow pulldown-cmark in these cases, where it departs from CommonMark 0.31.2
or keeps text by accident:

- a tab at the end of an ATX heading stays in the heading;
- a definition followed by a line of spaces leaves an empty paragraph;
- a task marker after a tab that makes it indented code is still a marker;
- leading spaces of continuation lines stay in raw inline HTML, and in a code span after a line
  that ends in a backslash;
- a tab after `>` before an HTML block becomes two spaces;
- an empty footnote definition makes its list loose;
- a fence whose one line has four or more spaces and no line ending;
- a backslash before a line ending and `]` is not a hard break;
- a lazy continuation line can be a table's header row;
- a table stops taking rows after 262,144 padded cells. Here the work budget is the limit.
