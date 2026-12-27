// The pulldown-cmark 0.13.0 side of the parity oracle and the matched benchmark.
// usage: parity MODE LIST ROOT [ROUNDS]
use pulldown_cmark::{html, CodeBlockKind, Event, Options, Parser, Tag, TagEnd};
use std::hint::black_box;
use std::io::Write;
use std::time::Instant;

// The bytes of content an event holds, so that the benchmark reads each one.
fn content(event: &Event) -> u64 {
    match event {
        Event::Text(s)
        | Event::Code(s)
        | Event::Html(s)
        | Event::InlineHtml(s)
        | Event::FootnoteReference(s) => s.len() as u64,
        _ => 0,
    }
}

fn options() -> Options {
    Options::ENABLE_TABLES
        | Options::ENABLE_FOOTNOTES
        | Options::ENABLE_STRIKETHROUGH
        | Options::ENABLE_TASKLISTS
}

fn sha256(data: &[u8]) -> String {
    let primes: Vec<u64> = (2u64..).filter(|n| (2..*n).all(|d| n % d != 0)).take(64).collect();
    let root = |n: u64, cube: bool| -> u32 {
        // The first 32 fraction bits of the square or cube root, by integer search.
        let (mut lo, mut hi) = (0u128, 1u128 << 40);
        while hi - lo > 1 {
            let m = (lo + hi) / 2;
            let small = if cube { m * m * m <= (n as u128) << 96 } else { m * m <= (n as u128) << 64 };
            if small { lo = m } else { hi = m }
        }
        lo as u32
    };
    let k: Vec<u32> = primes.iter().map(|&p| root(p, true)).collect();
    let mut h: Vec<u32> = primes[..8].iter().map(|&p| root(p, false)).collect();
    let mut m = data.to_vec();
    m.push(0x80);
    while m.len() % 64 != 56 {
        m.push(0);
    }
    m.extend_from_slice(&((data.len() as u64) * 8).to_be_bytes());
    for block in m.chunks(64) {
        let mut w: Vec<u32> = block.chunks(4).map(|b| u32::from_be_bytes(b.try_into().unwrap())).collect();
        for i in 16..64 {
            let a = w[i - 15].rotate_right(7) ^ w[i - 15].rotate_right(18) ^ (w[i - 15] >> 3);
            let b = w[i - 2].rotate_right(17) ^ w[i - 2].rotate_right(19) ^ (w[i - 2] >> 10);
            w.push(w[i - 16].wrapping_add(a).wrapping_add(w[i - 7]).wrapping_add(b));
        }
        let mut v = h.clone();
        for i in 0..64 {
            let s1 = v[4].rotate_right(6) ^ v[4].rotate_right(11) ^ v[4].rotate_right(25);
            let ch = (v[4] & v[5]) ^ (!v[4] & v[6]);
            let t1 = v[7].wrapping_add(s1).wrapping_add(ch).wrapping_add(k[i]).wrapping_add(w[i]);
            let s0 = v[0].rotate_right(2) ^ v[0].rotate_right(13) ^ v[0].rotate_right(22);
            let maj = (v[0] & v[1]) ^ (v[0] & v[2]) ^ (v[1] & v[2]);
            v.rotate_right(1);
            v[4] = v[4].wrapping_add(t1);
            v[0] = t1.wrapping_add(s0).wrapping_add(maj);
        }
        for i in 0..8 {
            h[i] = h[i].wrapping_add(v[i]);
        }
    }
    h.iter().map(|x| format!("{x:08x}")).collect()
}

fn esc(s: &str) -> String {
    s.replace('\\', "\\\\").replace('\n', "\\n")
}

// A destination as the writer encodes it, before its HTML escapes: the Hirsel tree holds that form.
fn address(url: &str) -> String {
    let mut out = String::new();
    pulldown_cmark_escape::escape_href(&mut out, url).unwrap();
    esc(&out.replace("&#x27;", "'").replace("&amp;", "&"))
}

// One event per line, with the text, code and HTML pieces that follow each other merged.
fn trace(source: &str) -> String {
    let mut out = String::new();
    let mut run: Option<(char, String)> = None;
    let mut code: Vec<bool> = Vec::new();
    let mut html = false;
    for event in Parser::new_ext(source, options()) {
        match &event {
            Event::Start(Tag::HtmlBlock) => html = true,
            Event::End(TagEnd::HtmlBlock) => html = false,
            _ => {}
        }
        let (tag, piece) = match &event {
            // The indentation of an HTML block comes as text.
            Event::Text(s) if html => ('H', s.to_string()),
            Event::Text(s) => ('t', s.to_string()),
            Event::Html(s) => ('H', s.to_string()),
            _ => (' ', String::new()),
        };
        if tag != ' ' {
            match &mut run {
                Some((t, s)) if *t == tag => s.push_str(&piece),
                _ => {
                    if let Some((t, s)) = run.take() {
                        if !s.is_empty() {
                            out.push_str(&format!("{t} {}\n", esc(&s)));
                        }
                    }
                    run = Some((tag, piece));
                }
            }
            continue;
        }
        if let Some((t, s)) = run.take() {
            if !s.is_empty() {
                out.push_str(&format!("{t} {}\n", esc(&s)));
            }
        }
        let line = match event {
            Event::Start(tag) => match tag {
                Tag::Paragraph => "+p".into(),
                Tag::Heading { level, .. } => format!("+{level}"),
                Tag::BlockQuote(_) => "+quote".into(),
                Tag::CodeBlock(kind) => {
                    code.push(true);
                    match kind {
                        CodeBlockKind::Fenced(info) => format!("+pre {}", esc(&info)),
                        CodeBlockKind::Indented => "+pre ".into(),
                    }
                }
                Tag::HtmlBlock => "+html".into(),
                Tag::List(Some(n)) => format!("+ol {n}"),
                Tag::List(None) => "+ul".into(),
                Tag::Item => "+li".into(),
                Tag::FootnoteDefinition(l) => format!("+note {}", esc(&l)),
                Tag::Table(a) => format!("+table {a:?}"),
                Tag::TableHead => "+thead".into(),
                Tag::TableRow => "+tr".into(),
                Tag::TableCell => "+cell".into(),
                Tag::Emphasis => "+em".into(),
                Tag::Strong => "+strong".into(),
                Tag::Strikethrough => "+del".into(),
                Tag::Link { dest_url, title, link_type, .. } => {
                    let mail = if link_type == pulldown_cmark::LinkType::Email { "mailto:" } else { "" };
                    format!("+a {mail}{} {}", address(&dest_url), esc(&title))
                }
                Tag::Image { dest_url, title, .. } => format!("+img {} {}", address(&dest_url), esc(&title)),
                other => panic!("unexpected {other:?}"),
            },
            Event::End(tag) => match tag {
                TagEnd::Paragraph => "-p".into(),
                TagEnd::Heading(level) => format!("-{level}"),
                TagEnd::BlockQuote(_) => "-quote".into(),
                TagEnd::CodeBlock => "-pre".into(),
                TagEnd::HtmlBlock => "-html".into(),
                TagEnd::List(true) => "-ol".into(),
                TagEnd::List(false) => "-ul".into(),
                TagEnd::Item => "-li".into(),
                TagEnd::FootnoteDefinition => "-note".into(),
                TagEnd::Table => "-table".into(),
                TagEnd::TableHead => "-thead".into(),
                TagEnd::TableRow => "-tr".into(),
                TagEnd::TableCell => "-cell".into(),
                TagEnd::Emphasis => "-em".into(),
                TagEnd::Strong => "-strong".into(),
                TagEnd::Strikethrough => "-del".into(),
                TagEnd::Link => "-a".into(),
                TagEnd::Image => "-img".into(),
                other => panic!("unexpected {other:?}"),
            },
            Event::Code(s) => format!("c {}", esc(&s)),
            Event::InlineHtml(s) => format!("h {}", esc(&s)),
            Event::FootnoteReference(l) => format!("ref {}", esc(&l)),
            Event::SoftBreak => "soft".into(),
            Event::HardBreak => "hard".into(),
            Event::Rule => "rule".into(),
            Event::TaskListMarker(b) => format!("task {b}"),
            other => panic!("unexpected {other:?}"),
        };
        out.push_str(&line);
        out.push('\n');
    }
    out
}

fn render(source: &str) -> String {
    let mut out = String::with_capacity(source.len() * 3 / 2);
    html::push_html(&mut out, Parser::new_ext(source, options()));
    out
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let names: Vec<String> = std::fs::read_to_string(&args[2]).unwrap().lines().map(String::from).collect();
    let docs: Vec<String> =
        names.iter().map(|n| std::fs::read_to_string(format!("{}/{n}", args[3])).unwrap()).collect();
    let rounds: u32 = args.get(4).map_or(1, |r| r.parse().unwrap());
    let mut out = std::io::BufWriter::new(std::io::stdout().lock());
    match args[1].as_str() {
        "--oracle" => {
            let (mut all, mut all_events) = (Vec::new(), Vec::new());
            for (name, doc) in names.iter().zip(&docs) {
                let (page, events) = (render(doc), trace(doc));
                writeln!(out, "@@ {name} {} {}", page.len(), events.len()).unwrap();
                out.write_all(page.as_bytes()).unwrap();
                out.write_all(events.as_bytes()).unwrap();
                all.extend_from_slice(page.as_bytes());
                all_events.extend_from_slice(events.as_bytes());
            }
            writeln!(out, "@@ html {} {}", all.len(), sha256(&all)).unwrap();
            writeln!(out, "@@ events {} {}", all_events.len(), sha256(&all_events)).unwrap();
        }
        "--bench-parse" => {
            let start = Instant::now();
            let mut events = 0u64;
            let mut held = 0u64;
            for _ in 0..rounds {
                for doc in &docs {
                    for event in Parser::new_ext(doc, options()) {
                        black_box(&event);
                        events += 1;
                        held += content(&event);
                    }
                }
            }
            let ns = start.elapsed().as_nanos();
            writeln!(out, "{{\"engine\":\"pulldown\",\"mode\":\"parse\",\"rounds\":{rounds},\"ns\":{ns},\"events\":{events},\"content\":{held}}}").unwrap();
        }
        "--bench-html" => {
            let mut pages: Vec<String> = Vec::new();
            let start = Instant::now();
            for _ in 0..rounds {
                pages.clear();
                for doc in &docs {
                    pages.push(render(doc));
                }
            }
            let ns = start.elapsed().as_nanos();
            let sha = sha256(pages.concat().as_bytes());
            writeln!(out, "{{\"engine\":\"pulldown\",\"mode\":\"html\",\"rounds\":{rounds},\"ns\":{ns},\"sha256\":\"{sha}\"}}").unwrap();
        }
        other => panic!("unknown mode {other}"),
    }
}
