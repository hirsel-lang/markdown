# hirsel.ai/markdown

A CommonMark 0.31.2 parser for Hirsel. The package is `hirsel.ai/markdown@1`: pure
Hirsel, `authority: []`, and it depends on `std@1` only.

The parser returns a tree of nodes with byte spans into your source. It does not render.

## Parsing

```hirsel
let budget = markdown.ParseBudget(source_bytes: 65536, work_items: 1048576, nesting: 128)
let nodes = markdown.parse(source, CommonMark, budget)?
let mut id = nodes[0].first
while id != 0 {
    let node = nodes[id]
    if let Heading(level) = node.kind {
        let text = string.slice(source, node.span.start, node.span.end)
        // ...
    }
    id = node.next
}
```

`markdown.parse(source, dialect, budget)` returns `Result[List[markdown.Node],
markdown.ParseLimit]`. Pass `CommonMark` for the standard grammar or `Wiki` to also
recognize `[[target]]` and `[[target|label]]` in inline content.

## The tree

The result is a flat tree of `Node` records in document order. Node zero is the
document. Follow `first` to its first child, then `next` to each sibling. A zero child or
sibling ends that chain.

Each node's `span` is a half-open byte range in the original UTF-8 source. Ranges include
the node's Markdown delimiters. A range that covers several lines can also include the
intervening container markers and line endings. A reference link spans its use. Its
definition can be elsewhere in the document, so parsing the use by itself may produce
text.

A heading's `section` starts at the heading and ends at the next heading of the same or a
higher rank, or at the end of the source. For a wikilink, `target` and `label` cover only
the bytes between the delimiters. Without a pipe the displayed label equals the target
and the label span is `None`. The target must be nonempty. A wikilink stays on one line,
and its target and label are literal strings.

## Limits

The caller sets `ParseBudget.source_bytes`, `work_items` and `nesting`. Nesting counts
the document at depth one. The parser caps it at 128. The result is `Error(SourceBytes)`,
`Error(WorkItems)` or `Error(Nesting)` if parsing exceeds a budget. Allocations also
follow the caller's memory limit.

## Raw HTML

Raw HTML blocks and inline tags are kept as source text in the tree (`HtmlBlock` and
`HtmlInline`), and link and image destinations are kept as written. A caller that renders
the tree as HTML must escape that text and check those destinations for its output;
[`hirsel.ai/html@1`](https://github.com/hirsel-lang/html) escapes by argument type and
admits only safe URL schemes.

## Laws

`laws.hirsel` parses all 652 CommonMark 0.31.2 spec examples and compares a test-only
rendering of each tree with the example's HTML from the upstream `spec.json`. It also
checks span validity and nesting for every example, wikilink and section spans, reference
link spans, and each budget refusal.

## License

MIT. The parser adapts algorithms from commonmark.js and entity data from cmark-gfm
(BSD-2-Clause); the laws embed the CommonMark spec examples (CC-BY-SA-4.0). See
[NOTICES.md](NOTICES.md).
