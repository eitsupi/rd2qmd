# rd2qmd

A fast Rd-to-Quarto Markdown converter written in Rust, with intelligent link resolution.

## Features

- **Blazing fast**: Converts 228 ggplot2 docs in ~0.13s with parallel processing
- **Smart link resolution**: Automatically resolves `\link{}` references to correct output files
- **External package links**: Resolves cross-package links using pkgdown URL conventions (e.g., `\link[dplyr]{mutate}` → `https://dplyr.tidyverse.org/reference/mutate.html`)
- **Topic index generation**: Outputs JSON index with topic metadata (name, title, aliases, lifecycle) for building reference sites
- **Quarto-ready**: Generates `.qmd` files with `{r}` executable code blocks and YAML frontmatter
- **Flexible Arguments format**: Supports Quarto native List-Tables (default), Pandoc Grid Tables, GFM Pipe Tables, and Markdown loose lists for the Arguments section (`--arguments-format list-table|grid-table|pipe-table|list`)
- **pkgdown-compatible metadata**: Adds `pagetitle` in pkgdown style (`"<title> — <name>"`) for SEO
- **No R required**: Pure Rust binary with no runtime R dependency

## Installation

### Cargo

```sh
cargo install --locked rd2qmd
```

### GitHub Releases

Pre-built binaries for Linux, macOS, and Windows are available on the [Releases](https://github.com/eitsupi/rd2qmd/releases) page. You can also use the installer scripts:

macOS / Linux:

```sh
curl --proto '=https' --tlsv1.2 -LsSf https://github.com/eitsupi/rd2qmd/releases/latest/download/rd2qmd-installer.sh | sh
```

Windows (PowerShell):

```powershell
powershell -ExecutionPolicy Bypass -c "irm https://github.com/eitsupi/rd2qmd/releases/latest/download/rd2qmd-installer.ps1 | iex"
```

## Usage

rd2qmd provides four subcommands:

- `convert` — convert Rd files to Quarto Markdown, R Markdown, or standard Markdown
- `parse` — parse Rd files to AST JSON (see [AST JSON I/O](#ast-json-io))
- `index` — generate a JSON topic index (see [Topic index generation](#topic-index-generation))
- `init` — create a starter `_rd2qmd.toml` configuration file

`-v, --verbose` and `-q, --quiet` are global flags available on every subcommand.

### Basic usage

```bash
# Convert a single file (outputs to same directory)
rd2qmd convert file.Rd

# Convert to a specific output file
rd2qmd convert file.Rd -o output.qmd

# Convert to standard Markdown instead of Quarto
rd2qmd convert file.Rd -f md
```

### Directory conversion

When converting a directory, rd2qmd builds an alias index for internal link resolution:

```bash
# Convert all .Rd files in a directory
rd2qmd convert man/ -o docs/

# Process subdirectories recursively
rd2qmd convert man/ -o docs/ -r

# Use parallel processing with 4 jobs
rd2qmd convert man/ -o docs/ -j4
```

### Options

| Option | Description |
|--------|-------------|
| `-o, --output <PATH>` | Output file or directory |
| `-f, --format <FORMAT>` | Output format: `qmd` (default), `md`, or `rmd` |
| `-j, --jobs <N>` | Number of parallel jobs (defaults to CPU count) |
| `-r, --recursive` | Process directories recursively |
| `--no-frontmatter` | Disable YAML frontmatter; use this for a visible body `# Title` in Markdown consumers that do not render YAML titles |
| `--no-pagetitle` | Skip pkgdown-style `pagetitle` metadata (`"<title> — <name>"`) |
| `--quarto-code-blocks <BOOL>` | Use `{r}` code blocks (auto-set based on format) |
| `--describe-format <FORMAT>` | Description list format: `pandoc-definition-list` (default; unsupported by q2), `quarto-definition-list` (Quarto 1.11.7+ / q2), `list`, or `headings` (CommonMark/GFM) |
| `--arguments-format <FORMAT>` | Arguments format: `list-table` (default), `grid-table`, `pipe-table`, or `list` |
| `--input-format <FORMAT>` | Input format: `rd` (default) or `ast` (see [AST JSON I/O](#ast-json-io)) |
| `-v, --verbose` | Verbose output |
| `-q, --quiet` | Only show errors |

### Link resolution options

Rd help topic links come in two classes, and each class has its own
resolution chain. Every step is a URL template; `{package}`, `{topic}`, and
`{file}` placeholders are filled per link:

- **Qualified links** (`\link[pkg]{topic}`) name their target package:
  1. `package_urls` map — per-package URL templates, from the config file
     and/or automatic external link resolution (see below)
  2. `--external-link-url` template
  3. plain inline code (link target dropped)
- **Unqualified links** (`\link{topic}`) don't name a package:
  1. the package's own alias index (directory mode), rendered with the
     `internal_link_url` template (default: `{file}.<output extension>`)
  2. `--unqualified-link-url` template
  3. plain inline code (link target dropped)

| Option | Description |
|--------|-------------|
| `--external-link-url <TEMPLATE>` | URL template for qualified links whose package has no known documentation URL. Placeholders: `{package}`, `{topic}`. Default: `https://rdrr.io/pkg/{package}/man/{topic}.html` |
| `--no-external-link-url` | Disable the qualified-link fallback; such links become plain inline code |
| `--unqualified-link-url <TEMPLATE>` | URL template for unqualified links that alias resolution cannot resolve (typically base R topics). Placeholder: `{topic}`. Default: `https://rdrr.io/r/base/{topic}.html` |
| `--no-unqualified-link-url` | Disable the unqualified-link fallback; such links become plain inline code |

The defaults point at [rdrr.io](https://rdrr.io/), an aggregator that hosts
documentation for all CRAN packages, so links keep working in static sites
out of the box. Two common customizations:

- **Point specific packages at their own documentation sites** with a
  `[links.package_urls]` map in the config file (or let external link
  resolution build it automatically):

  ```toml
  [links.package_urls]
  dplyr = "https://dplyr.tidyverse.org/reference/{topic}.html"
  ```

- **Emit a custom URI scheme for documentation viewers**: a Markdown viewer
  with access to R's help system — such as a terminal help browser — can
  intercept the links and open the topics itself. Nothing needs to serve
  these URIs; the scheme is chosen and interpreted by the consumer.

  ```sh
  rd2qmd convert man/ -o docs/ \
    --external-link-url "x-r-help:{package}/{topic}" \
    --unqualified-link-url "x-r-help:{topic}"
  ```

The config file (`_rd2qmd.toml`) additionally supports
`links.internal_link_url` to override how alias-resolved internal links are
rendered (e.g. `/reference/{file}.html` for a site with its own URL layout).

With `--recursive`, only templates starting with `{file}` or `./{file}` use
a path relative to the linking page for `{file}`. All other templates use
a path relative to the output root. For example, when `nested/a.qmd` links
to topic `b` at the output root, the template determines the generated URL.

| Template | Generated URL |
| --- | --- |
| `{file}.qmd` | `../b.qmd` |
| `./{file}.qmd` | `./../b.qmd` |
| `reference/{file}.html` | `reference/b.html` |
| `/reference/{file}.html` | `/reference/b.html` |
| `https://example.com/{file}.html` | `https://example.com/b.html` |

A relative prefix such as `reference/` leaves the URL relative to the linking
page. A browser viewing `/nested/a.html` resolves `reference/b.html` to
`/nested/reference/b.html`. Use `/reference/` to link from the site root.

#### Known limitation: unqualified links cannot be attributed to a package

The Rd source of an unqualified link (`\link{topic}`) does not say which
package owns the topic. R itself resolves this dynamically at display time
by searching the current package first and then the other installed
packages — information a static converter does not have. rd2qmd replicates
the first step exactly (the alias index covers the package's own topics),
but every remaining unqualified link is rendered with the single
`--unqualified-link-url` template, which assumes base R by default. An
unqualified link to a topic from another package — say `\link{lm}`, which
lives in stats — therefore produces a wrong URL
(`https://rdrr.io/r/base/lm.html` instead of `.../r/stats/lm.html`).

In practice this stays small: cross-package links are conventionally
anchored (`\link[stats]{lm}`), and `R CMD check` flags unresolvable links.
Where it matters you can point the template at a search page, or pass
`--no-unqualified-link-url` to prefer plain inline code over a possibly
wrong link. Custom URI scheme consumers are unaffected: a viewer with
access to R's help system receives `x-r-help:{topic}` and performs the
same dynamic search-path resolution R would.

### External link options

External link resolution automatically fills the `package_urls` map:
rd2qmd searches your local R libraries for each referenced package's own
documentation site (pkgdown URL conventions). Packages it cannot resolve
fall back to `--external-link-url`. These options require the
`external-links` feature (enabled by default):

| Option | Description |
|--------|-------------|
| `--r-lib-path <PATH>` | R library path to search for packages (repeatable) |
| `--cache-dir <DIR>` | Cache directory for pkgdown.yml files |
| `--no-external-links` | Disable external package link resolution |

You can get your R library paths by running `.libPaths()` in R:

```r
.libPaths()
#> [1] "/home/user/R/x86_64-pc-linux-gnu-library/4.4"
#> [2] "/usr/local/lib/R/site-library"
#> [3] "/usr/lib/R/library"
```

### Topic index generation

Generate a JSON index of all topics with metadata for building reference sites:

```bash
# Generate index to stdout (pipe to jq for filtering)
rd2qmd index man/
rd2qmd index man/ | jq '.topics[] | select(.lifecycle)'

# Generate index while converting
rd2qmd convert man/ -o docs/ --topic-index index.json

# Generate an index from AST JSON produced by `parse`
rd2qmd index tmp_ast/ --input-format ast
```

`index` also accepts `--input-format <rd|ast>` (see [AST JSON I/O](#ast-json-io)) to scan `.json` files instead of `.Rd` files.

The index includes topic name, output file, title, aliases, and lifecycle stage.
The `file` field is a filesystem path relative to the output root, regardless
of where you save the index. It preserves the filename without percent-encoding.
For example, the index stores `v#2/c.qmd` even when a link uses `v%232/c.qmd`.

```json
{
  "topics": [
    {
      "name": "my_func",
      "file": "my_func.qmd",
      "title": "My Function",
      "aliases": ["my_func", "myFunc"],
      "lifecycle": "deprecated"
    }
  ]
}
```

The `lifecycle` field is omitted for topics without a lifecycle badge. Supported stages: `experimental`, `stable`, `superseded`, `deprecated`, and legacy stages (`maturing`, `questioning`, `soft_deprecated`, `defunct`, `retired`).

### AST JSON I/O

The `parse` subcommand parses Rd files into AST JSON instead of converting them directly, letting external tooling inspect or rewrite the parsed document before a later `convert` run turns it into Markdown:

```bash
# Parse a single file (default output: input stem + .json)
rd2qmd parse man/foo.Rd -o foo.json

# Parse a directory, one .json per .Rd file
rd2qmd parse man/ -o ast_dir/ -j4
```

| Option | Description |
|--------|-------------|
| `-o, --output <PATH>` | Output file or directory |
| `-r, --recursive` | Process directories recursively |
| `-j, --jobs <N>` | Number of parallel jobs (defaults to CPU count) |
| `-v, --verbose` | Verbose output |
| `-q, --quiet` | Only show errors |

`parse` has no conversion options (frontmatter, link resolution, etc.) since those apply only when producing Markdown, and it does not read `_rd2qmd.toml`. It also performs no internal-topic filtering — every file is exported, since filtering `\keyword{internal}` topics is the responsibility of the final `convert`/`index` step.

Each output file is an envelope around the parsed document:

```json
{
  "version": 2,
  "source": "foo.Rd",
  "sourceFiles": ["R/foo.R"],
  "document": { ... }
}
```

- `version` — schema version. Reading a mismatched version is an error.
- `source` — the original Rd file name, so JSON-processing tools can filter by file. This is informational metadata only: output file names and link targets are derived from the `.json` file names (which `parse` mirrors from the `.Rd` names), so keep the file names unchanged when feeding AST JSON back to `convert`.
- `sourceFiles` — R source files recorded in roxygen2 header comments; metadata about the document, not part of the AST itself.
- `document` — the parsed Rd document AST.

The AST is output-format-independent: links are stored with their raw Rd semantics (package and topic name), and URL resolution plus the `.qmd`/`.md` extension are only applied when converting. This means a single `parse` run can feed both `qmd` and `md` output later.

The AST JSON structure mirrors rd2qmd's internal types, so producing and consuming it with the same rd2qmd version is recommended; the `version` field guards against mismatches across versions.

One thing to keep in mind when rewriting text nodes: text inside a section (for example `\usage`) can be split across multiple AST text nodes when Rd macros such as `\method{}{}` are present, so simple string replacement across a section's raw text should account for that.

Feed AST JSON back into `convert` (or `index`) with `--input-format ast`; a `.json` input is also auto-detected in single-file mode without the flag:

```bash
rd2qmd parse man/ -o tmp_ast/
# rewrite text nodes inside tmp_ast/*.json with any tool/language you like
rd2qmd convert tmp_ast/ --input-format ast -o docs/man/ --topic-index index.json
```

Directory-mode features such as alias/internal-link resolution work identically with AST input, as long as the file names produced by `parse` are kept.

### Example control options

These options control how `\dontrun{}` and `\donttest{}` example code is handled:

| Option | Description |
|--------|-------------|
| `--exec-dontrun` | Make `\dontrun{}` code executable (`{r}` blocks) |
| `--no-exec-donttest` | Make `\donttest{}` code non-executable (` ```r ` blocks) |

Default behavior (pkgdown-compatible):
- `\dontrun{}` → non-executable (` ```r `), because it means "never run this code"
- `\donttest{}` → executable (`{r}`), because it means "don't run during testing" but should run normally

Use `--exec-dontrun` to make `\dontrun{}` code executable, or `--no-exec-donttest` to make `\donttest{}` code non-executable.

### HTML conditional content

Rd files use `\if{html}{...}` to embed content intended only for HTML renderers (CRAN HTML manual, pkgdown, etc.). This often includes raw HTML such as asciicast terminal-output blocks with inline `<span>` styling. By default, rd2qmd **excludes** this content to produce clean Markdown suitable for GitHub, LLMs, and other non-HTML contexts.

Use `--include-html-output` to include `\if{html}{...}` blocks when targeting an HTML-capable renderer such as Quarto HTML output.

`\ifelse{html}{then}{else}` is not affected by this flag — the `then` branch is always used, which preserves lifecycle badges (rendered as Markdown image links) and similar structured content that has a meaningful non-HTML representation.

### Equations

Rd equations carry an optional second argument with a plain-text representation intended for text terminals — `\eqn{\lambda^x}{lambda^x}` — which R's own text help uses. By default, rd2qmd ignores it and outputs LaTeX math (`$...$` for `\eqn`, `$$...$$` for `\deqn`), which suits math-capable renderers such as Quarto.

Use `--prefer-ascii-math` (config: `output.prefer_ascii_math`) when targeting a renderer without math support, such as a terminal pager. Equations with a non-blank ASCII representation are then output as inline code (`\eqn`) or a plain code block (`\deqn`, preserving the layout of multi-line representations such as matrices). Equations without one (e.g. the one-argument form `\eqn{\lambda}`) fall back to LaTeX math as usual.

## Output formats

All formats put the title in YAML frontmatter instead of a body heading. Use `--no-frontmatter` to restore a body `# Title` for renderers such as plain GitHub file preview or Pandoc's default Markdown output.

### Quarto Markdown (`.qmd`)

The default format produces Quarto-compatible markdown with:
- YAML frontmatter with title and pagetitle (pkgdown style: `"<title> — <name>"`)
- Executable R code blocks using `{r}` syntax
- Internal links resolved to `.qmd` files

Use `-f rmd` for R Markdown (`.Rmd`) output with identical content.

### Standard Markdown (`.md`)

Use `-f md` for standard markdown with:
- YAML frontmatter with title and pagetitle
- Plain `r` code blocks (non-executable)
- Internal links resolved to `.md` files

Unlike Quarto, not all `.md` consumers render a YAML frontmatter title as a visible heading; use `--no-frontmatter` when portability requires a body heading.

### Arguments format

The Arguments section is rendered using `--arguments-format`. Rd argument descriptions can contain rich content such as lists and multiple paragraphs — `pipe-table` cannot fully represent this and flattens it with `<br>`. Use `--arguments-format` to select the format based on your target renderer:

| | `list-table` (default) | `grid-table` | `pipe-table` | `list` |
|---|---|---|---|---|
| Quarto 1.9+ | ✅ | ✅ | ✅ | ✅ |
| Quarto 2 (q2) | ✅ | ❌ (`Q-2-39`) | ⚠️ (`Q-2-9` for `<br>`) | ✅ |
| Plain Pandoc / Quarto < 1.9 | ❌ | ✅ | ✅ | ✅ |
| GFM / general Markdown | ❌ | ❌ | ✅ | ✅ |

For q2 Arguments sections, use `list-table` or `list` to preserve block content
without these table diagnostics. Nested `\describe{}` lists are controlled
separately by `--describe-format`; see [Description list format](#description-list-format)
for the combined q2 settings.

**`list-table`** (default) — Quarto native syntax, supports full block elements. Recommended for Quarto 1.9+ and q2 workflows:

```markdown
::: {.list-table header-rows=1}

- - Argument
  - Description

- - `x`
  - A simple description.

- - `opts`
  - Available options:

    - option A
    - option B

:::
```

**`grid-table`** — Pandoc Grid Table syntax, supports block elements. Works with Quarto 1.x and plain Pandoc, but rejected by q2 with error `Q-2-39`:

```markdown
+----------+-------------------------------------+
| Argument | Description                         |
+==========+=====================================+
| `x`      | A simple description.               |
+----------+-------------------------------------+
| `opts`   | Available options:                  |
|          |                                     |
|          | - option A                          |
|          | - option B                          |
+----------+-------------------------------------+
```

**`pipe-table`** — Standard GFM pipe table. Broadest rendering compatibility (GitHub, most Markdown renderers), but block elements are flattened with `<br>`. In q2, these HTML breaks cause warning `Q-2-9` (inline-only cells without `<br>` avoid this warning):

```markdown
| Argument | Description |
|:---|:---|
| `x` | A simple description. |
| `opts` | Available options: <br>- option A <br>- option B |
```

**`list`** — Markdown loose list with argument names as bold inline code. Supports full block elements and works everywhere (GFM, Pandoc, Quarto):

```markdown
- **`x`**

  A simple description.

- **`opts`**

  Available options:

  - option A
  - option B
```

### Description list format

Rd `\describe{}` lists appear in glossaries and in ggproto/R6 method documentation,
including ggplot2's `Coord` and `Facet`. Use `--describe-format` to select their
representation, including nested descriptions:

- `pandoc-definition-list` (default): Pandoc definition lists. Requires a
  renderer with Pandoc's definition-list support, such as Quarto 1; q2 does
  not support this syntax: it can warn with `Q-2-54` and render definitions
  as literal text. For q2 definition lists, use `quarto-definition-list`.
  The former name
  `definition-list` still selects this format, with a deprecation warning.
  It will select the Quarto `.definition-list` format in a future release, so
  use `pandoc-definition-list` to keep the current output.
- `quarto-definition-list`: Quarto's `::: {.definition-list}` div holding a
  bullet list, which Quarto 1.11.7+ and q2 render as a definition list. Each
  item is the term followed by a one-item bullet list with its description;
  an empty description becomes a zero-width space (`&#8203;`). Older Quarto
  versions show it as a nested bullet list.
- `list`: ordinary Markdown bullet lists with bold terms. Preserves paragraphs,
  inline formatting, links, code examples, and nested lists in CommonMark/GFM.
- `headings`: terms become headings one level below their enclosing section
  (for example, H3 under an H2 Methods section). Nested descriptions use the
  next heading level; descriptions below H6 use ordinary bullet lists instead.
  Useful for long method descriptions.

Inside Arguments pipe tables, `headings` falls back to `list`: cells use bold
terms with bullet markers and `<br>` separators. Pipe tables cannot preserve
block headings, nested list structure, or code blocks. Descriptions outside
the table keep the selected format.

Empty description labels use a zero-width space (`&#8203;`) in definition lists
and bullet lists so the body stays in its item. In `headings` format, an empty
heading is retained to separate the description from the preceding entry.

`--arguments-format` controls the top-level `\arguments{}` section independently.
For q2, use `quarto-definition-list` together with the default `list-table`
Arguments format, including for descriptions nested inside Arguments cells:

```sh
rd2qmd convert man/ -o docs/ --describe-format quarto-definition-list
```

For a Markdown viewer without definition-list or Quarto extensions, use both:

```sh
rd2qmd convert man/ -o docs/ -f md --no-frontmatter \
  --arguments-format list --describe-format list
```

Selecting `-f md` alone does not change these list-format defaults. Other Rd
constructs, such as tables and math, may still require renderer-specific options.

The configuration file supports the same setting, with explicit CLI values
(including `--describe-format pandoc-definition-list`) taking precedence:

```toml
[output]
arguments_format = "list"
describe_format = "list"
```

## Examples

Convert ggplot2 documentation to Quarto:

```bash
rd2qmd convert ggplot2/man/ -o docs/reference/ -v
```

Convert a single function's documentation:

```bash
rd2qmd convert ggplot2/man/geom_point.Rd -o geom_point.qmd
```

Convert to standard Markdown for a static site:

```bash
rd2qmd convert ggplot2/man/ -o docs/ -f md
```

## Performance

rd2qmd is designed to be fast. Here are benchmark results converting ggplot2's documentation (228 Rd files, 734 aliases, 16 external package references):

| Configuration                      | 1 job  | 2 jobs | 4 jobs |
|------------------------------------|--------|--------|--------|
| Without external link resolution   | ~0.2s  | ~0.2s  | ~0.2s  |
| With external links (warm cache)   | ~1.0s  | ~0.9s  | ~0.8s  |
| With external links (cold cache)   | ~1.0s  | -      | -      |

Notes:

- External link resolution fetches pkgdown.yml from package websites on first run (cold cache)
- Cached results are reused on subsequent runs (warm cache)
- Actual times vary by environment; parallel speedup depends on I/O characteristics

Run your own benchmark:

```bash
git clone --depth 1 https://github.com/tidyverse/ggplot2 /tmp/ggplot2
cargo run --release --example benchmark -- /tmp/ggplot2/man \
  $(Rscript -e 'cat(paste("--r-lib-path", .libPaths(), collapse=" "))')
```

## Roadmap

- Integration with [tree-sitter-qmd](https://github.com/quarto-dev/quarto-markdown) for syntax-aware Quarto document manipulation

## Related projects

This project is built on:

- [markdown-rs](https://github.com/wooorm/markdown-rs) - Markdown parser in Rust. rd2qmd uses its mdast (Markdown AST) types for intermediate representation.
- [r-description-rs](https://github.com/jelmer/r-description-rs) - R DESCRIPTION file parser in Rust, used for reading package metadata.

This project was inspired by:

- [pkgdown](https://pkgdown.r-lib.org/) - The standard tool for building R package documentation websites. rd2qmd follows pkgdown's URL conventions for external links and its semantics for `\dontrun{}`/`\donttest{}` example handling.
- [altdoc](https://altdoc.etiennebacher.com/) - A lightweight alternative to pkgdown supporting Quarto, Docsify, Docute, and MkDocs. Converts Rd to qmd via R's `tools::Rd2HTML()`.
- [pkgsite](https://github.com/edgararuiz/pkgsite) - A Quarto-based R package documentation generator that converts Rd files to Quarto documents.
- [downlit](https://downlit.r-lib.org/) - Syntax highlighting and automatic linking for R code, used by pkgdown.
- [rd2md](https://github.com/comet-ml/rd2md) - A Python-based Rd to Markdown converter.
- [rd2markdown](https://github.com/Genentech/rd2markdown) - An R package for Rd to Markdown conversion.

## License

MIT
