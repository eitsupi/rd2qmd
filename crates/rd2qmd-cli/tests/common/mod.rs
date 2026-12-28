use pulldown_cmark::{CodeBlockKind, Event, Options, Parser, Tag};

/// Snapshot the complete parse event stream, including empty containers, so
/// text cannot silently move out of a list item while keeping a test green.
pub fn structure(markdown: &str, options: Options) -> String {
    let mut output = String::new();
    let mut depth = 0;
    for event in Parser::new_ext(markdown, options) {
        match event {
            Event::Start(tag) => {
                let label = match tag {
                    Tag::Link {
                        link_type,
                        dest_url,
                        title,
                        id,
                    } => format!(
                        "Link({link_type:?}, {:?}, {:?}, {:?})",
                        dest_url.as_ref(),
                        title.as_ref(),
                        id.as_ref()
                    ),
                    Tag::Image {
                        link_type,
                        dest_url,
                        title,
                        id,
                    } => format!(
                        "Image({link_type:?}, {:?}, {:?}, {:?})",
                        dest_url.as_ref(),
                        title.as_ref(),
                        id.as_ref()
                    ),
                    Tag::CodeBlock(CodeBlockKind::Fenced(lang)) => {
                        format!("CodeBlock({:?})", lang.as_ref())
                    }
                    other => format!("{other:?}"),
                };
                output.push_str(&format!("{}+ {label}\n", "  ".repeat(depth)));
                depth += 1;
            }
            Event::End(tag) => {
                depth -= 1;
                output.push_str(&format!("{}- {tag:?}\n", "  ".repeat(depth)));
            }
            Event::Text(text) => output.push_str(&format!(
                "{}Text({:?})\n",
                "  ".repeat(depth),
                text.as_ref()
            )),
            Event::Code(text) => output.push_str(&format!(
                "{}Code({:?})\n",
                "  ".repeat(depth),
                text.as_ref()
            )),
            leaf => output.push_str(&format!("{}{leaf:?}\n", "  ".repeat(depth))),
        }
    }
    assert_eq!(depth, 0);
    output
}
