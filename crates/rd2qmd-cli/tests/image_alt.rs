use pulldown_cmark::{Event, Options, Parser, Tag, TagEnd};
use rd2qmd_core::{ArgumentsFormat, RdConvertOptions};

#[test]
fn image_alt_survives_pipe_table_parsing() {
    let input = r"\name{test}
\title{Test}
\description{\tabular{ll}{\figure{plot.png}{[a|b] \\| c}\tab next\cr}}
\arguments{\item{x}{\subsection{next | \figure{x.png}{a|b}}{body}}}";
    let parsed = rd2qmd_source::parse(input).unwrap();
    let markdown = rd2qmd_core::convert_rd_document(
        parsed.document(),
        &RdConvertOptions {
            arguments_format: ArgumentsFormat::PipeTable,
            ..Default::default()
        },
    );

    // Record each cell separately so a pipe cannot silently move an image
    // or its neighboring text into a different column.
    let mut cells = Vec::new();
    let mut events = Parser::new_ext(&markdown, Options::ENABLE_TABLES);
    while let Some(event) = events.next() {
        match event {
            Event::Start(Tag::Table(align)) => assert_eq!(align.len(), 2),
            Event::Start(Tag::TableCell) => {
                let mut cell = String::new();
                for event in events.by_ref() {
                    match event {
                        Event::Start(Tag::Image { dest_url, .. }) => {
                            cell.push_str(&format!("<{dest_url}:"));
                        }
                        Event::End(TagEnd::Image) => cell.push('>'),
                        Event::Text(text) | Event::Code(text) => cell.push_str(&text),
                        Event::InlineHtml(html) => cell.push_str(&html),
                        Event::End(TagEnd::TableCell) => break,
                        other => panic!("unexpected table content: {other:?}"),
                    }
                }
                cells.push(cell);
            }
            _ => {}
        }
    }
    assert_eq!(
        cells,
        [
            r"<plot.png:[a|b] \| c>",
            "next",
            "Argument",
            "Description",
            "x",
            "### next | <x.png:a|b> <br>body",
        ]
    );
}
