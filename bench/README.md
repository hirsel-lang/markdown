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

`hirsel/` depends on a published revision of this package, not on the files beside it. To
measure another one, run `hirsel add "git+https://github.com/hirsel-lang/markdown#REV"` in a
copy of `hirsel/` outside this repository, with `pinned.lock` renamed to `hirsel.lock`, and copy
both files back. The lock has another name here because `hirsel/` is not a member of the
workspace around it, and Hirsel refuses to read such a lock in place.
