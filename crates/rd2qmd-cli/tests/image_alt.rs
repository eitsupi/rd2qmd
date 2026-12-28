mod common;

use common::structure;
use pulldown_cmark::Options;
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

    insta::assert_snapshot!(structure(&markdown, Options::ENABLE_TABLES));
}
