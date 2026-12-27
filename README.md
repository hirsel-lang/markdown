# hirsel.ai/markdown

A CommonMark 0.31.2 parser and HTML renderer for Hirsel. The package is
`hirsel.ai/markdown@1`: pure Hirsel, `authority: []`, and it depends on `std@1` only.

The parser returns a tree of nodes with byte spans into your source and the text they
hold. The renderer writes that tree as HTML into a buffer you own, and is safe for
Markdown you did not write. `markdown.events(tree)` provides a document-order event view
over the same content slices.

## Parsing

```hirsel
let budget = markdown.ParseBudget(source_bytes: 65536, work_items: 1048576, nesting: 128)
let tree = markdown.parse(source, CommonMark, budget)?
let mut id = tree.nodes[0].first
while id != 0 {
    let node = tree.nodes[id]
    match node.kind {
        Heading(level, section) => {
            let written = string.slice(source, node.span.start, node.span.end)
            // ...
        },
        CodeBlock(code, info) => {
            let literal = string.slice(tree.text, code.start, code.end)
            // ...
        },
        _ => {},
    }
    id = node.next
}
```

`markdown.parse(source, dialect, budget)` returns `Result[markdown.Tree,
markdown.ParseLimit]`. Pass `CommonMark` for the standard grammar, `Wiki` to also recognize `[[target]]` and
`[[target|label]]` in inline content, or `Gfm` for tables, footnotes, strikethrough and task
lists.

## The tree

The result is a `Tree`: `nodes`, a flat tree of `Node` records in document order, and
`text`, one `String` that holds the content of every node. Node zero is the document. Follow `first` to its first child, then `next` to each sibling. A zero child or
sibling ends that chain.

Each node's `span` is a half-open byte range in the original UTF-8 source. Ranges include
the node's Markdown delimiters. A range that covers several lines can also include the
intervening container markers and line endings. A reference link spans its use. Its
definition can be elsewhere in the document, so parsing the use by itself may produce
text.

A node's content is in its `Kind` as a `Slice`, a half-open byte range of `tree.text`: the
literal of `Text`, `Code`, `HtmlInline`, `HtmlBlock` and `CodeBlock`, a code block's info
string, and the destination and title of `Link` and `Image`. The content is decoded:
entities and backslash escapes are resolved and destinations are percent-encoded. No
node owns a string, so a tree is two allocations. Literal text that is adjacent in the
source is one `Text` node.

`Heading(level, section)` holds the source span of its section, which starts at the
heading and ends at the next heading of the same or a higher rank, or at the end of the
source. `Wikilink(target, label)` holds the source spans of the bytes between the
delimiters. Without a pipe the label span is the target span. The label is also the
wikilink's one child, a `Text` node. The target must be nonempty. A wikilink stays on one
line, and its target and label are literal strings.

## GFM

`Gfm` follows pulldown-cmark 0.13.0 with its tables, footnotes, strikethrough and task
lists enabled, both in what it parses and in the HTML that `render` writes for the tree:

- A table's header row needs as many cells as its delimiter row. Shorter body rows are padded
  and longer ones cut. `\|` is a literal pipe in a cell, also in code and raw HTML.
- `[^label]: text` defines a footnote, in any container. Lines indented by four spaces
  continue it. `[^label]` is a reference only if the label is defined, and notes are numbered
  by first reference or definition, whichever comes first.
- `~text~` and `~~text~~` are both strikethrough.
- `[ ]`, `[x]` and `[X]` at the start of a list item are task markers: a `TaskListMarker`
  node, the first child of the item's paragraph.

[`bench/parity`](bench/README.md#parity-with-pulldown-cmark) compares both on 274 documents:
the HTML and the events are equal byte for byte. Where pulldown-cmark departs from CommonMark
0.31.2 and `Gfm` does not follow, that file lists the case.

Autolinks without `<` and `>`, smart punctuation and heading identifiers are not supported.
Raw HTML is kept or dropped by the `RawHtml` policy, not by GFM's tag filter.

## Events

`markdown.events(tree)` returns `List[markdown.Event]`. Structural nodes emit `Start`
and `End`, while text, code, HTML and line breaks emit leaf events. A leaf's `Slice`
indexes `tree.text`, so the event stream does not allocate copies of content.

`markdown.each_event(source, dialect, budget, visit)` parses and gives `visit` the same events
in the same order without building a tree. `visit` is a
`scoped fn(Bytes, markdown.Event, markdown.Span)`: the text that the event's slices index, the
event, and its source span. The text is lent for the call only. Inlines are parsed as the walk
reaches them, so `visit` can have had events before the result is `Error(WorkItems)` or
`Error(Nesting)`.

A byte order mark at the start of the source is skipped.

## Limits

The caller sets `ParseBudget.source_bytes`, `work_items` and `nesting`. Nesting counts
the document at depth one, and an unclosed `[` does not count. The parser caps it at 128.
The result is `Error(SourceBytes)`, `Error(WorkItems)` or `Error(Nesting)` if parsing
exceeds a budget. A source of 1 GiB or more is `Error(SourceBytes)` under any budget,
because the parser stores offsets in 32 bits. Allocations also follow the caller's memory limit.

## Rendering

```hirsel
let tree = markdown.parse(source, CommonMark, budget)?
let mut out: Bytes = list.new()
markdown.render(mut out, tree, Omit)?
```

`markdown.render(mut out, tree, policy)` appends the HTML of a parsed tree to `out` and
returns `Result[(), markdown.RenderError]`. It follows the CommonMark reference renderer:
all 652 spec examples render to the spec's HTML byte for byte. It builds no `String`; text
is escaped straight into `out`. A wikilink renders as its label text, since the renderer
cannot know where a target lives.

`markdown.html(mut out, source, dialect, budget, policy)` parses and renders in one call,
without a tree. It appends the same HTML, and returns `Result[(), markdown.ParseLimit]`. Use it
when you need only the HTML, and `parse` with `render` when you also read or change the tree.

`policy` is a `markdown.RawHtml` and has no default:

| Policy | Raw HTML blocks and inline tags | Link and image destinations |
|---|---|---|
| `Omit` | written as nothing | written when relative, `http`, `https`, `mailto` or `tel`; otherwise `href=""` or `src=""` |
| `Trusted` | written as they are in the source | written as the spec says, whatever the scheme |

Use `Omit` for any Markdown you did not write yourself. Use `Trusted` only for your own
text: its output can hold any element, any attribute and script.

### What `Omit` guarantees

For any input, the output of `render` and `html` under `Omit` holds:

- only the elements `p`, `h1` to `h6`, `blockquote`, `ul`, `ol`, `li`, `pre`, `code`, `hr`,
  `br`, `a`, `img`, `em` and `strong`, and for a `Gfm` tree `del`, `table`, `thead`, `tbody`,
  `tr`, `th`, `td`, `input`, `sup` and `div`;
- only the attributes `href` and `title` on `a`, `src`, `alt` and `title` on `img`, `class`
  on `code` and `start` on `ol`, and for a `Gfm` tree `style` on `th` and `td`, `disabled`,
  `type` and `checked` on `input`, `class` on `sup`, and `class` and `id` on `div`;
- no `href` or `src` that a browser reads with a scheme other than `http`, `https`,
  `mailto` or `tel`;
- no comment, declaration or processing instruction.

Everything else from the source is text, with `&`, `<`, `>` and `"` written as references.
The destination rule is the `SafeUrl` rule of
[`hirsel.ai/html@1`](https://github.com/hirsel-lang/html): besides the scheme, it refuses
`http:` and `https:` without `//host`, `//` without a host, and `&` before the first `/`,
`?` or `#`. `data:` URLs are refused for images too. The guarantee holds for any
`Tree`, not only for one from `parse`.

It does not make a destination trustworthy: `https://evil.example/` is written. A `class`
on `code` is `language-` and the first word of a fence's info string, without a second `language-`
when the word has one, which is the
author's text. The `id` of a footnote's `div` is its label, also the author's text.

### Refusals

`render` returns `Error(TreeOrder)` for an empty node list or one whose child and sibling
indices do not follow document order, `Error(HeadingLevel)` for a heading level outside 1
to 6, and `Error(TextRange)` for a slice that is not a range of the tree's text. A tree from `parse` is never refused. After an error `out` is back at its
entry length.

## Example

[Run the template example](examples/template.hirsel) with
`hirsel run examples --locked --grant Stdout`. It fills in a Markdown template and
renders the document as HTML.

## Laws

`hirsel test . --all` runs thirteen laws in `laws.hirsel`, `pathological.hirsel` and
`upstream.hirsel`. No expected value comes from the package.

1. All 652 CommonMark 0.31.2 spec examples parse to a tree with valid, nested spans and
   render under `Trusted` to the example's HTML from the upstream `spec.json`, byte for
   byte.
2. Wikilink and heading section spans equal hand-derived byte ranges.
3. A reference link spans only its use.
4. Each budget refuses with its own limit.
5. The `Omit` guarantee above, over an injection corpus of 60 documents, the 652 spec
   examples and 4000 seeded random documents, in every dialect. The oracle is an HTML
   tokenizer written from the WHATWG states and the scheme rule of the WHATWG URL parser.
6. A table of exact output bytes derived by hand, and the refusals.
7. The 25 cmark 0.31.1 pathological inputs, and ten more shapes from commonmark.js and
   markdown-it. Of the cmark inputs, seventeen render their whole expected HTML, derived
   by hand from the upstream regex, within 64 work items per source byte. Seven are deeper
   than the nesting limit of 128 (blocks or inlines) and refuse with `Nesting`. The `to_commonmark` row is skipped because the package renders HTML only.
   The ten others, and one of this package's own with links between emphasis, render their
   whole hand-derived HTML within the same work limit.
8. The regression examples of cmark 0.31.1 and commonmark.js render to their upstream HTML,
   except commonmark.js 35: it drops raw HTML from an image's `alt`, while cmark and this
   package keep it as text. A line break in an `alt` is a space, as in cmark; CommonMark
   does not say.
   Seven more cases follow CommonMark 0.31.2 where cmark 0.31.1 departs from it: a tab
   before a line ending stays, a lazy line loses its indentation everywhere, `---` after a
   definition is a rule, an escaped `&` in an info string is literal, a declaration may
   follow an unclosed comment, and `--->`, `??>` and `]]]>` close what they end.
9. All 2125 character references of the HTML standard decode to their scalars.
10. A leading byte order mark is skipped and spans still count it.
11. 26 GFM documents parse to a tree with valid, nested spans and render under `Trusted` to
    the HTML of pulldown-cmark 0.13.0, byte for byte.
12. The event stream opens and closes every container around its leaves in source order.
13. Repeated GFM delimiters parse within 64 work items per source byte, or refuse with
    `Nesting`.

Laws 1, 3, 8, 9 and 11 also hold `each_event` to the events of the tree and `html` to the HTML of
`render`, and law 5 holds `html` to `render` and to the refusals of `parse`.

## License

MIT. The parser and the renderer adapt algorithms from commonmark.js and entity data from cmark-gfm
(BSD-2-Clause), and GFM rules from pulldown-cmark (MIT); the laws embed the CommonMark spec examples (CC-BY-SA-4.0) and the cmark pathological inputs (BSD-2-Clause). See
[NOTICES.md](NOTICES.md).
