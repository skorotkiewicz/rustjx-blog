use pulldown_cmark::{CodeBlockKind, Event, Options, Parser, Tag, TagEnd, html};
use std::sync::LazyLock;
use syntect::{
    html::{ClassStyle, ClassedHTMLGenerator},
    parsing::SyntaxSet,
};

static SYNTAXES: LazyLock<SyntaxSet> = LazyLock::new(SyntaxSet::load_defaults_newlines);
static SANITIZER: LazyLock<ammonia::Builder<'static>> = LazyLock::new(|| {
    let mut builder = ammonia::Builder::default();
    builder
        .url_schemes(["http", "https", "mailto"].into())
        .add_tags(["input"])
        // These attributes are only produced by our parser. Raw HTML is escaped below.
        .add_tag_attributes("input", ["type", "disabled", "checked"])
        .add_tag_attributes("span", ["class"])
        .add_tag_attributes("div", ["id", "class"])
        .add_tag_attributes("sup", ["class"])
        .add_tag_attributes("blockquote", ["class"]);
    builder
});

/// Render sanitized Markdown for a post.
pub fn render(source: &str) -> String {
    render_with(source, "md-footnote-", false)
}

/// Keep comment footnotes local to each comment and don't load commenter-supplied images.
pub fn render_comment(source: &str, id: i64) -> String {
    render_with(source, &format!("md-comment-{id}-footnote-"), true)
}

fn render_with(source: &str, footnote_prefix: &str, comment: bool) -> String {
    let options = Options::ENABLE_TABLES
        | Options::ENABLE_STRIKETHROUGH
        | Options::ENABLE_TASKLISTS
        | Options::ENABLE_FOOTNOTES
        | Options::ENABLE_GFM;
    let mut parser = Parser::new_ext(source, options);
    let events = std::iter::from_fn(|| {
        let event = match parser.next()? {
            Event::Html(raw) | Event::InlineHtml(raw) => Event::Text(raw),
            // Namespaced fragments cannot shadow existing page IDs such as `discussion`.
            Event::Start(Tag::FootnoteDefinition(name)) => Event::Start(Tag::FootnoteDefinition(
                format!("{footnote_prefix}{name}").into(),
            )),
            Event::FootnoteReference(name) => {
                Event::FootnoteReference(format!("{footnote_prefix}{name}").into())
            }
            // Preserve explicit newlines in existing comments.
            Event::SoftBreak if comment => Event::HardBreak,
            Event::Start(Tag::CodeBlock(CodeBlockKind::Fenced(info))) => {
                let mut code = String::new();
                for event in parser.by_ref() {
                    match event {
                        Event::End(TagEnd::CodeBlock) => break,
                        Event::Text(text) => code.push_str(&text),
                        _ => {}
                    }
                }
                let language = info.split_whitespace().next().unwrap_or("");
                let mut block = String::new();
                if let Some(highlighted) = highlight(&code, language) {
                    block = format!("<pre><code>{highlighted}</code></pre>\n");
                } else {
                    html::push_html(
                        &mut block,
                        [
                            Event::Start(Tag::CodeBlock(CodeBlockKind::Indented)),
                            Event::Text(code.into()),
                            Event::End(TagEnd::CodeBlock),
                        ]
                        .into_iter(),
                    );
                }
                Event::Html(block.into())
            }
            event => event,
        };
        Some(event)
    });
    let mut output = String::new();
    html::push_html(
        &mut output,
        events.filter(|event| {
            !comment
                || !matches!(
                    event,
                    Event::Start(Tag::Image { .. }) | Event::End(TagEnd::Image)
                )
        }),
    );
    SANITIZER.clean(&output).to_string()
}

fn highlight(code: &str, language: &str) -> Option<String> {
    if language.is_empty() {
        return None;
    }
    let syntax = SYNTAXES.find_syntax_by_token(language)?;
    let mut generator = ClassedHTMLGenerator::new_with_class_style(
        syntax,
        &SYNTAXES,
        ClassStyle::SpacedPrefixed { prefix: "hl-" },
    );
    for line in code.split_inclusive('\n') {
        generator
            .parse_html_for_line_which_includes_newline(line)
            .ok()?;
    }
    Some(generator.finalize())
}

#[cfg(test)]
mod tests {
    use super::render;

    #[test]
    fn renders_markdown_and_highlights_known_languages() {
        let output = render(
            "## Heading\n\n**bold** and `code` and ~~old~~. [Link](https://example.com)\n\n| key | value |\n| --- | --- |\n| x | 1 |\n\n- [x] Done\n\n```rust\nlet value = 42;\n```\n\nText[^a]\n\n[^a]: A footnote.",
        );
        assert!(output.contains("<h2>Heading</h2>"), "{output}");
        assert!(output.contains("<strong>bold</strong>") && output.contains("<code>code</code>"));
        assert!(
            output.contains("<del>old</del>") && output.contains("href=\"https://example.com\"")
        );
        assert!(output.contains("<table>") && output.contains("<th>key</th>"));
        assert!(output.contains("type=\"checkbox\"") && output.contains("disabled=\"\""));
        assert!(output.contains("hl-keyword"), "{output}");
        assert!(
            output.contains("href=\"#md-footnote-a\"") && output.contains("id=\"md-footnote-a\"")
        );
    }

    #[test]
    fn escapes_html_and_unsafe_urls_and_handles_unknown_fences() {
        let output = render(
            "<script>bad()</script>\n\nHi <img src=x onerror=bad()>\n\n[bad](jAvAsCrIpT:bad()) ![picture](data:bad) [safe](/blog)\n\n```not-a-language\n<script>example()</script>\n```\n\n    a < b",
        );
        assert!(
            !output.contains("<script") && !output.contains("<img src="),
            "{output}"
        );
        assert!(!output.contains("href=\"jAvAsCrIpT") && !output.contains("src=\"data:"));
        assert!(output.contains("href=\"/blog\""));
        assert!(
            output.contains("<pre><code>&lt;script&gt;example()&lt;/script&gt;\n</code></pre>"),
            "{output}"
        );
        assert!(
            output.contains("<pre><code>a &lt; b</code></pre>"),
            "{output}"
        );
    }
}
