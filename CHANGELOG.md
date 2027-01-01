# Changelog

## [Unreleased]

### Fixed

- Preserve subdirectories in internal links and topic indexes with `--recursive`. (#136)
  - Rust API: `RdPackage::alias_index()` and `resolve_alias()` now return paths relative to the package root without the file extension (e.g. `nested/b`).

## [0.7.1] - 2026-12-28

### Fixed

- Escape Markdown syntax in image alt text. Previously, alt text with an unmatched bracket (for example `\figure{plot.png}{Interval (0, 1]}`) made Pandoc read the whole image as plain text. (#131)
  - Rust API: `rd2qmd_mdast::Image::alt` is now treated as plain text, and the writer escapes it. Callers that escaped the text themselves must pass it unescaped.

## [0.7.0] - 2026-11-14

### Added

- Add the `quarto-definition-list` description list format (`DescribeFormat::QuartoDefinitionList`), which writes Quarto's `::: {.definition-list}` div. Quarto 1.11.7+ and q2 render it as a definition list. (#114)
  - **Breaking:** `DescribeFormat` gains the `QuartoDefinitionList` variant, and `WriterOptions` gains a `definition_list_syntax` field (`DefinitionListSyntax::Pandoc` by default). Exhaustive matches and struct literals must handle them, for example with `..Default::default()`.

- Expose `rd2qmd_mdast::render_blocks_fragment` to render isolated blocks without frontmatter or surrounding whitespace. (#109)

### Changed

- **Breaking:** Rename the default description list format to `pandoc-definition-list` (`DescribeFormat::PandocDefinitionList`), naming it after the syntax it uses. (#113)
  - Rust API: `DescribeFormat::DefinitionList` is removed; use `DescribeFormat::PandocDefinitionList`.
  - The former CLI and config value `definition-list` still selects the same format and prints a deprecation warning. The JSON schema marks it as deprecated. In a future release, `definition-list` will select the Quarto `.definition-list` format instead; use `pandoc-definition-list` to keep the current output.
- Arguments cells in the `list-table`, `list` and `grid-table` formats now use the same Markdown conventions as the rest of the document, including `_x_` emphasis and autolinks (`<url>`) when link text equals its URL. (#109)
- CLI help and README now explain q2/Quarto compatibility for Arguments and description-list formats, including q2 diagnostics and the recommended combination of `list-table` and `quarto-definition-list`. (#116)

### Fixed

- Write frontmatter with a YAML emitter that quotes and escapes every value. Titles wrapped across lines in the Rd source are written on one line. Previously the continuation line of a wrapped `title` or `pagetitle` started in column 0, which YAML 1.2 forbids; q2 rejected such pages, while Quarto 1 accepted them. (#115)
  - `lifecycle` and `format` values are now double-quoted like the other fields (for example `lifecycle: "deprecated"`). The YAML value is unchanged.
- A list item whose first block is a nested list now writes the nested list on the marker line (`- - a`). q2 rejected the previous form, an empty marker line followed by the list. (#114)
- Bare brace groups in Rd text (for example `{ a, b } text`) no longer drop their content. The group is now rendered in place without the braces, as R does. Braces inside `\code{}`, `\verb{}` and `\preformatted{}` are unchanged. (#110)
- Correct block rendering in Arguments cells. (#109)
  - Cells that start with a code block or display equation now render validly in the `list-table` and `list` formats. Previously the `list-table` form failed to parse in q2.
  - Remove a spurious blank line before the closing fence of code blocks in `grid-table` cells.
- Indent lines after a hard line break (`\cr`) inside a list item under the item, so they stay inside it instead of relying on lazy continuation. (#109)
- A `\describe{}` item whose description is only a list (for example `\item{a}{\itemize{...}}`) no longer turns the first list item into an indented code block in the Pandoc definition-list format. (#112)
- Remove extra blank lines after lists, definition lists, and code blocks inside list items and definition descriptions. (#111)
  - A tight list whose item holds a table or a definition list is no longer read as loose by CommonMark parsers.
- Emphasis directly inside a word (for example `before\emph{em}after`) is no longer lost in common cases. It is now written with `*` where `_` would not be recognized as an emphasis delimiter. Some nested combinations (such as emphasis inside a word at the edge of strong text) are still not recognized. (#109)

## [0.6.0] - 2026-10-03

### Added

- Add configurable description-list output via `--describe-format definition-list|list|headings`, `output.describe_format`, and the core `DescribeFormat` API. (#86)
  - `list` preserves paragraphs, code examples, and nesting for CommonMark/GFM consumers.
  - `headings` uses section-relative headings, falling back to lists below H6 and inside Arguments pipe tables.
  - The default remains Pandoc definition lists; `arguments_format` controls the Arguments section independently.
  - **Breaking:** Add `describe_format` to `RdConvertOptions`, `RdToMdastOptions`, and `PackageConvertOptions`. Exhaustive struct literals must supply the field or use `..Default::default()`.

### Changed

- **Breaking:** Make grid-table generation optional for library consumers. (#88)
  - Enable the default-disabled `grid-table` Cargo feature in `rd2qmd-core` or `rd2qmd-package` to use `ArgumentsFormat::GridTable` and its `tabled` dependency.
  - `ArgumentsFormat` is now non-exhaustive; all downstream matches must include a wildcard, regardless of enabled features.
  - The CLI continues to support grid tables, with unchanged arguments, configuration, and default list-table output.
- Update `rd-ast` and `rd-source` to `0.5.0`. (#83, #85, #93)

### Fixed

- Preserve boundary whitespace outside emphasis and strong spans in ordinary output and argument tables. (#87)
  - Padded Rd text and description labels render correctly, and empty formatting spans no longer emit stray Markdown delimiters.
  - Empty description labels retain their list membership using a zero-width character reference; the headings format retains an empty heading.

## [0.5.3] - 2026-08-30

### Changed

- Update the `rd-ast` and `rd-source` dependencies to `0.4.0`. (#78)

## [0.5.2] - 2026-08-12

### Changed

- Update the `rd-ast` and `rd-source` dependencies to `0.3.1`, and disable `rd-ast`'s default features so that the optional compression codecs (and their `liblzma` link) can never be pulled into the dependency graph. (#69)

## [0.5.1] - 2026-07-31

### Fixed

- Indent every line of a block element nested in a `\describe{}` item, not just its first line. Code block bodies and closing fences were emitted at column 0, which terminated the definition list under strict CommonMark parsers. (#62)
- Start a block element nested in an `\itemize{}` item on its own line instead of appending it to the preceding paragraph text. (#62)
- Derive a list item's continuation indent from its actual marker width. A fixed two-space assumption under-indented block elements in `\enumerate{}` items, letting them escape the item. (#62)

## [0.5.0] - 2026-07-26

### Changed

- **Breaking:** Migrate Rd parsing from the in-tree `rd-parser` crate to `rd-ast`/`rd-source` from the [r-documentation-rs](<https://github.com/eitsupi/r-documentation-rs>) (#50):
  - `rd2qmd-core`'s public API now operates directly on `rd_ast::RdDocument` (`convert_rd_document`, `rd_to_mdast`); the previous `RdConverter`/`convert_rd_content` API and all `rd_parser` re-exports are removed.
  - Bump the AST JSON envelope format version from 1 to 2 to match the new document shape.
  - Remove the `lifecycle` and `roxygen` Cargo library feature flags; roxygen2 fenced-code-block detection is now always enabled.
- Update the `rd-ast` and `rd-source` dependencies to `0.1.0`.
- Recoverable parser diagnostics are now surfaced end-to-end through the CLI, package converter, and topic index instead of being silently dropped. (#50)

### Added

- Add `RdConvertOptions::source_files_override` so library callers converting an externally produced `RdAstEnvelope` can preserve its authoritative `source_files` instead of having it silently re-derived from the AST. (#50)

### Fixed

- Complete uniform suppression of the duplicate Rd title heading when YAML frontmatter is enabled across all output formats. (#49)
- Preserve special-character macros, encoded text, and link/S4-class/DOI display text when extracting frontmatter metadata. (#49)
- Enable a TLS backend for `reqwest` so external link resolution can actually fetch HTTPS `pkgdown.yml` sites instead of silently failing. (#49)
- Escape inline code spans that start with `r` plus whitespace so Quarto's knitr engine doesn't misinterpret literal code as executable inline R. (#49)
- Fix several conversion bugs found during the rd-parser migration review (#50):
  - Table-cell/equation whitespace handling now collapses only line endings, preserving intentional same-line spacing and ASCII-equation layout.
  - Link/image destinations containing whitespace, control characters, angle brackets, or parentheses are now wrapped in `<...>` for valid CommonMark; titles have line endings flattened and quotes/backslashes escaped.
  - `\tabular`, `\describe`, and `\preformatted` content nested inside `\arguments` is no longer silently dropped under the grid-table/pipe-table formats, and a list item's later block children are no longer dropped.
  - Pipe characters in table cells (including tables and definition lists nested inside `\arguments`) are now escaped correctly instead of being corrupted.
  - `\method`/`\S3method`/`\S4method` appearing outside `\usage` now render as their bare generic call instead of being silently dropped.

## [0.4.0] - 2026-07-05

### Added

- Add a `parse` subcommand that parses Rd files (single file or directory) to AST JSON instead of converting them directly, so external tooling can inspect or rewrite the parsed document before running `convert`. The output is a versioned envelope (`{"version": 1, "source": ..., "sourceFiles": ..., "document": ...}`) around an output-format-independent AST — links keep their raw Rd semantics, with URL resolution and `.qmd`/`.md` extensions applied only at conversion time. (#43)
- Add `--input-format <rd|ast>` to `convert` and `index` to read AST JSON produced by `parse` instead of `.Rd` files (a `.json` input is auto-detected in single-file mode without the flag). Directory-mode features such as alias/internal-link resolution work identically with AST input. (#43)
- Add `--prefer-ascii-math` option (config: `output.prefer_ascii_math`) to prefer the plain-text representation of `\eqn{latex}{ascii}` / `\deqn{latex}{ascii}` equations over LaTeX math, for renderers without math support such as terminal pagers. `\eqn` is output as inline code and `\deqn` as a plain code block. (#39)

### Changed

- **Breaking:** Redesign the link resolution options around the two Rd link classes (qualified `\link[pkg]{topic}` and unqualified `\link{topic}`), replacing the previous mechanism-based options:

  | Old | New |
  |-----|-----|
  | `--unresolved-link-url` / `links.unresolved_url` | `--unqualified-link-url` / `links.unqualified_link_url` |
  | `--external-package-fallback` / `external.fallback_url` | `--external-link-url` / `links.external_link_url` |
  | `external_package_urls` (base URL map, library API only) | `links.package_urls` (full URL template map with `{topic}` placeholder, now also configurable in `_rd2qmd.toml`) |
  | `LinkOptions::output_extension` (library API) | `links.internal_link_url` (full URL template with `{file}` placeholder; defaults to `{file}.<output extension>`) |

  Qualified links resolve through `package_urls`, then `--external-link-url` (default: `https://rdrr.io/pkg/{package}/man/{topic}.html`, now applied even when external link resolution is disabled), then inline code. Unqualified links resolve through the alias index rendered with `internal_link_url`, then `--unqualified-link-url` (default: `https://rdrr.io/r/base/{topic}.html`), then inline code. Both fallbacks can be disabled with `--no-external-link-url` / `--no-unqualified-link-url`.

  External link resolution no longer synthesizes fallback URLs itself; packages it cannot resolve now fall back to `--external-link-url`. Manually specified `links.package_urls` entries take precedence over automatically resolved ones. (#37)

- Links whose text equals their URL (e.g. from `\url{}`) are now written as CommonMark autolinks (`<https://example.com>` instead of `[https://example.com](https://example.com)`), so renderers that display link URLs alongside the text no longer show the URL twice. (#38)

- **Breaking:** Conversion is now a `convert` subcommand instead of the top-level command, e.g. `rd2qmd man/ -o docs/` becomes `rd2qmd convert man/ -o docs/`. Running `rd2qmd` with no arguments now shows the help text instead of erroring. `-v`/`--verbose` and `-q`/`--quiet` are now global flags accepted by every subcommand (e.g. `rd2qmd index -v`). (#42)

### Fixed

- Preserve whitespace following `\eqn` and `\deqn` macros when their optional second argument is absent. (#40)

## [0.3.0] - 2026-07-02

### Changed

- **Breaking:** `\if{html}{...}` blocks are now excluded from Markdown output by default. Use `--include-html-output` to restore the previous behavior for HTML-capable renderers such as Quarto HTML (#35).

## [0.2.0] - 2026-06-14

### Added

- Add `list` format for arguments output (#28).

### Changed

- **Breaking:** Rename `--arguments-table` and `arguments_table` to `--arguments-format` and `arguments_format` (#28).
- **Breaking:** Rename `grid` and `pipe` values to `grid-table` and `pipe-table`, and change the default arguments output format to `list-table` (#27).

### Fixed

- Preserve nested lists, tables, definition lists, and multi-paragraph content in argument descriptions (#28).

## [0.1.1] - 2026-05-19

### Fixed

- Fix macro name parsing for `\dots)`, `\ldots,` etc. where trailing punctuation was incorrectly included in the macro name (#21)
- Fix zero-arg macro terminators (`\dots{}`, `\tab{}`, `\cr{}`) no longer emit spurious `{}` in output (#21)
- Preserve literal braces in `\usage{}` and `\examples{}` sections (#21)

## [0.1.0] - 2026-04-04

Initial release.
