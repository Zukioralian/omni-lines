use crate::Counts;

// Languages with the same lexical rules share a syntax; no file content is decoded.
#[derive(Clone, Copy, PartialEq)]
enum Syntax {
    Plain,
    Hash,
    Slash,
    Ini,
    Vim,
    Asm,
    Nasm,
    Batch,
    Percent,
    Autoconf,
    C,
    Cpp,
    NestedC,
    Rust,
    Go,
    Js,
    Java,
    Kotlin,
    Php,
    Css,
    Html,
    Sql,
    Shell,
    Python,
    Perl,
    Ruby,
    Nim,
    Lua,
    Cmake,
    Elisp,
    Lisp,
    PowerShell,
    Haskell,
    Ocaml,
    Julia,
    Toml,
    Nix,
    Fortran,
    FSharp,
}
use Syntax::*;
type Language = (&'static str, Syntax);

fn by_name(name: &str) -> Option<Language> {
    Some(match name {
        "CMakeLists.txt" | "CMakeLists.txt.in" => ("CMake", Cmake),
        "Makefile" | "makefile" | "GNUmakefile" | "Kbuild" | "Makefile.am" | "Makefile.in" => {
            ("Makefile", Hash)
        }
        "Kconfig" => ("Kconfig", Hash),
        "meson.build" | "meson_options.txt" | "meson.options" => ("Meson", Python),
        "configure.ac" | "configure.in" => ("Autoconf", Autoconf),
        "BUILD" | "BUILD.bazel" | "WORKSPACE" | "WORKSPACE.bazel" => ("Starlark", Python),
        "Dockerfile" | "Containerfile" => ("Dockerfile", Hash),
        "Jenkinsfile" => ("Groovy", Java),
        "Gemfile" | "Rakefile" | "Vagrantfile" => ("Ruby", Ruby),
        "go.mod" | "go.work" => ("Go Module", Slash),
        ".bashrc" | ".bash_profile" | ".profile" | ".zshrc" | ".zprofile" | "PKGBUILD" => {
            ("Shell", Shell)
        }
        ".vimrc" | "vimrc" | "gvimrc" | ".gvimrc" => ("Vim Script", Vim),
        ".emacs" => ("Emacs Lisp", Elisp),
        ".editorconfig" | ".gitmodules" => ("INI", Ini),
        ".clang-format" | ".clang-tidy" => ("YAML", Hash),
        ".gn" => ("GN", Hash),
        _ if name.ends_with(".md") || name.ends_with(".rst") || name.ends_with(".txt") => {
            return None;
        }
        _ if name.starts_with("Makefile.") => ("Makefile", Hash),
        _ if name.starts_with("Kconfig.") => ("Kconfig", Hash),
        _ if name.starts_with("Dockerfile.") => ("Dockerfile", Hash),
        _ => {
            // e.g. config.h.in and foo.cmake.in
            let (stem, ext) = name.strip_suffix(".in").unwrap_or(name).rsplit_once('.')?;
            if stem.is_empty() {
                return None;
            }
            return by_extension(ext);
        }
    })
}

fn by_extension(ext: &str) -> Option<Language> {
    // Keep conventional case-sensitive overrides before the ASCII-folding fallback.
    Some(match ext {
        "c" | "h" => ("C", C),
        "C" | "H" | "cc" | "cpp" | "cxx" | "c++" | "hh" | "hpp" | "hxx" | "h++" | "ipp" | "tpp"
        | "inl" | "ixx" | "cppm" => ("C++", Cpp),
        "m" => ("Objective-C", C),
        "mm" => ("Objective-C++", Cpp),
        "cu" | "cuh" => ("CUDA", Cpp),
        "cl" => ("OpenCL", C),
        "cs" | "csx" => ("C#", Java),
        "rs" => ("Rust", Rust),
        "go" => ("Go", Go),
        "zig" | "zon" => ("Zig", Slash),
        "nim" | "nims" | "nimble" => ("Nim", Nim),
        "java" => ("Java", Java),
        "kt" | "kts" => ("Kotlin", Kotlin),
        "scala" | "sc" => ("Scala", Kotlin),
        "swift" => ("Swift", Kotlin),
        "dart" => ("Dart", Kotlin),
        "groovy" | "gradle" => ("Groovy", Java),
        "vala" | "vapi" => ("Vala", C),
        "js" | "jsx" | "mjs" | "cjs" | "jsm" => ("JavaScript", Js),
        "ts" | "tsx" | "mts" | "cts" => ("TypeScript", Js),
        "qml" => ("QML", Js),
        "php" | "php3" | "php4" | "php5" | "phtml" => ("PHP", Php),
        "html" | "htm" | "xhtml" => ("HTML", Html),
        "xml" | "xsl" | "xslt" | "xsd" | "xul" | "ui" | "qrc" | "plist" | "csproj" => ("XML", Html),
        "vue" => ("Vue", Html),
        "svelte" => ("Svelte", Html),
        "css" => ("CSS", Css),
        "scss" | "sass" => ("Sass", C),
        "less" => ("Less", C),
        "sql" => ("SQL", Sql),
        "py" | "pyi" | "pyw" | "pyx" | "pxd" => ("Python", Python),
        "rb" | "rake" | "gemspec" => ("Ruby", Ruby),
        "pl" | "pm" | "t" => ("Perl", Perl),
        "lua" | "luau" | "rockspec" => ("Lua", Lua),
        "sh" | "bash" | "zsh" | "ksh" | "fish" | "bats" | "bashrc" | "zshrc" => ("Shell", Shell),
        "awk" => ("AWK", Hash),
        "tcl" | "tk" => ("Tcl", Hash),
        "ps1" | "psm1" | "psd1" => ("PowerShell", PowerShell),
        "bat" | "cmd" => ("Batch", Batch),
        "vim" | "vimrc" => ("Vim Script", Vim),
        "el" => ("Emacs Lisp", Elisp),
        "lisp" | "lsp" | "asd" => ("Common Lisp", Lisp),
        "scm" | "ss" | "sld" => ("Scheme", Lisp),
        "clj" | "cljs" | "cljc" | "edn" => ("Clojure", Elisp),
        "yuck" => ("Yuck", Elisp),
        "hs" => ("Haskell", Haskell),
        "ml" | "mli" | "mll" | "mly" => ("OCaml", Ocaml),
        "fs" | "fsi" | "fsx" => ("F#", FSharp),
        "f" | "f90" | "f95" | "f03" | "f08" => ("Fortran", Fortran),
        "ex" | "exs" => ("Elixir", Python),
        "erl" | "hrl" => ("Erlang", Percent),
        "r" => ("R", Hash),
        "jl" => ("Julia", Julia),
        "s" | "S" | "sx" => ("Assembly", Asm),
        "asm" | "nasm" => ("Assembly", Nasm),
        "glsl" | "frag" | "vert" | "geom" | "comp" | "tesc" | "tese" | "vs" | "vsh" | "fsh" => {
            ("GLSL", C)
        }
        "hlsl" | "hlsli" | "fx" | "effect" => ("HLSL", C),
        "wgsl" => ("WGSL", NestedC),
        "metal" => ("Metal", Cpp),
        "dts" | "dtsi" | "dtso" => ("Device Tree", C),
        "proto" => ("Protocol Buffers", C),
        "idl" | "webidl" | "mojom" => ("IDL", C),
        "l" | "lex" => ("Lex", C),
        "y" | "yacc" => ("Yacc", C),
        "cmake" => ("CMake", Cmake),
        "mk" | "mak" | "make" => ("Makefile", Hash),
        "m4" => ("M4", Autoconf),
        "gn" | "gni" => ("GN", Hash),
        "gyp" | "gypi" => ("GYP", Python),
        "bzl" | "bazel" | "star" => ("Starlark", Python),
        "nix" => ("Nix", Nix),
        "graphql" | "gql" => ("GraphQL", Python),
        "pro" | "pri" | "prf" => ("qmake", Hash),
        "dockerfile" => ("Dockerfile", Hash),
        "json" => ("JSON", Plain),
        "jsonc" | "json5" => ("JSON with Comments", C),
        "toml" => ("TOML", Toml),
        "yml" | "yaml" => ("YAML", Hash),
        "ini" | "cfg" | "conf" | "desktop" | "service" | "timer" | "socket" | "target"
        | "mount" | "path" | "network" | "link" => ("INI", Ini),
        "csv" | "tsv" => ("CSV", Plain),
        _ if ext.len() <= 16 && ext.bytes().any(|b| b.is_ascii_uppercase()) => {
            let mut buf = [0; 16];
            let lower = &mut buf[..ext.len()];
            lower.copy_from_slice(ext.as_bytes());
            lower.make_ascii_lowercase();
            return by_extension(str::from_utf8(lower).ok()?);
        }
        _ => return None,
    })
}

/// Data and config formats. Counted, but apart from programming languages:
/// a theme table must not inflate a project's code size.
pub fn is_data_language(language: &str) -> bool {
    matches!(
        language,
        "JSON"
            | "JSON with Comments"
            | "YAML"
            | "TOML"
            | "XML"
            | "INI"
            | "CSV"
            | "XML Property List"
            | "OpenStep Property List"
            | "Hosts File"
            | "Ignore List"
            | "Git Attributes"
            | "Git Config"
            | "EditorConfig"
            | "Properties"
    )
}

fn shebang(data: &[u8]) -> Option<Language> {
    let first = data.strip_prefix(b"#!")?.split(|&b| b == b'\n').next()?;
    let mut words = str::from_utf8(first).ok()?.split_ascii_whitespace();
    let mut bin = words.next()?.rsplit('/').next()?;
    if bin == "env" {
        bin = words
            .find(|s| !s.starts_with('-') && !s.contains('='))?
            .rsplit('/')
            .next()?;
    }
    let bin = bin.trim_end_matches(|c: char| c.is_ascii_digit() || c == '.');
    by_extension(match bin {
        "python" | "pypy" => "py",
        "ruby" => "rb",
        "perl" => "pl",
        "node" | "nodejs" | "bun" => "js",
        "deno" => "ts",
        "lua" | "luajit" => "lua",
        "dash" | "ash" | "bash" | "sh" | "zsh" | "ksh" | "fish" => "sh",
        "awk" | "gawk" | "mawk" => "awk",
        "wish" | "tclsh" => "tcl",
        "pwsh" => "ps1",
        "guile" => "scm",
        "emacs" => "el",
        "php" => "php",
        "julia" => "jl",
        "Rscript" => "r",
        _ => return None,
    })
}

fn extensionless(name: &str) -> bool {
    !name.trim_start_matches('.').contains('.')
}

/// Languages whichlang-rs knows that this scanner does not count:
/// prose stays out, as it did before, and lockfiles stay out even
/// though generated files in general are included.
fn countable(lang: &whichlang_rs::Language, name: &str) -> bool {
    let lower = name.to_ascii_lowercase();
    !lower.ends_with(".md")
        && !lower.ends_with(".markdown")
        && !lower.ends_with(".rst")
        && !lower.ends_with(".txt")
        && lang.kind != "prose"
        && !matches!(lang.name, "Text" | "Markdown" | "reStructuredText")
        && !matches!(
            name,
            ".gitignore"
                | ".gitattributes"
                | ".gitmodules"
                | "Cargo.lock"
                | "yarn.lock"
                | "pnpm-lock.yaml"
                | "poetry.lock"
                | "Gemfile.lock"
                | "composer.lock"
                | "go.sum"
                | "flake.lock"
        )
}

fn detect(path: &str, data: Option<&[u8]>) -> Option<&'static whichlang_rs::Language> {
    let name = path.rsplit('/').next().unwrap();
    let lang = whichlang_rs::detect(std::path::Path::new(path), data)?;
    countable(lang, name).then_some(lang)
}

/// Ambiguous extension with actual heuristic evidence. Without
/// evidence the table above keeps its default, Perl for .pl and
/// Objective-C for .m, instead of a guess from rule order.
fn detect_strict(path: &str, data: &[u8]) -> Option<&'static whichlang_rs::Language> {
    let name = path.rsplit('/').next().unwrap();
    let lang = whichlang_rs::detect_strict(std::path::Path::new(path), Some(data))?;
    countable(lang, name).then_some(lang)
}

/// Keep the names this scanner has always reported, so language
/// history does not split when detection gets more precise.
fn normalize(name: &'static str) -> &'static str {
    match name {
        "ARM Assembly" | "Unix Assembly" | "Motorola 68K Assembly" => "Assembly",
        "Batchfile" => "Batch",
        "Awk" => "AWK",
        "JSON5" | "JSONC" => "JSON with Comments",
        "Vim script" | "Vim9 Script" => "Vim Script",
        other => other,
    }
}

/// Lexer syntax for a detected language, when this scanner has one.
/// Languages without an entry are counted by whichlang-rs itself.
fn syntax_for(language: &str) -> Option<Syntax> {
    Some(match language {
        "Blood" | "Wind" => C,
        "C" | "Objective-C" => C,
        "C++" | "Objective-C++" | "CUDA" => Cpp,
        "Rust" => Rust,
        "Go" => Go,
        "JavaScript" | "TypeScript" | "TSX" => Js,
        "Java" | "C#" | "Groovy" => Java,
        "Kotlin" | "Scala" | "Swift" | "Dart" => Kotlin,
        "PHP" => Php,
        "CSS" | "SCSS" | "Sass" | "Less" => Css,
        "HTML" | "XML" | "Vue" | "Svelte" => Html,
        "SQL" | "PLpgSQL" | "TSQL" => Sql,
        "Shell" | "Bash" | "Zsh" => Shell,
        "Python" | "Elixir" | "Crystal" => Python,
        "Ruby" => Ruby,
        "Perl" | "Raku" => Perl,
        "Lua" => Lua,
        "Haskell" | "Elm" | "PureScript" => Haskell,
        "OCaml" | "Standard ML" => Ocaml,
        "F#" => FSharp,
        "Fortran" | "Fortran Free Form" => Fortran,
        "Julia" => Julia,
        "Assembly" => Asm,
        "GLSL" | "HLSL" => C,
        "CMake" => Cmake,
        "Makefile" | "Dockerfile" | "YAML" | "Nix" => Hash,
        "TOML" => Toml,
        "INI" | "EditorConfig" | "Git Config" | "Properties" => Ini,
        "JSON" | "CSV" | "TSV" => Plain,
        "JSON with Comments" => C,
        "Vim Script" => Vim,
        "Emacs Lisp" | "Clojure" => Elisp,
        "Common Lisp" | "Scheme" | "Racket" => Lisp,
        "Erlang" | "MATLAB" => Percent,
        "PowerShell" => PowerShell,
        "Batch" => Batch,
        "Meson" | "Starlark" | "Bazel" => Python,
        "Nim" => Nim,
        "Zig" => Slash,
        _ => return None,
    })
}

pub(crate) fn candidate(path: &str) -> bool {
    let name = path.rsplit('/').next().unwrap();
    extensionless(name) || by_name(name).is_some() || detect(path, None).is_some()
}

/// Extensions several languages claim. The table above picks one
/// by extension alone, whichlang-rs reads the content with the
/// GitHub Linguist heuristics: a C++ header stops counting as C, a
/// MATLAB file stops counting as Objective-C.
fn ambiguous(name: &str) -> bool {
    let Some((_, ext)) = name.rsplit_once('.') else {
        return false;
    };
    matches!(
        ext,
        "h" | "hh"
            | "m"
            | "pl"
            | "pm"
            | "t"
            | "ts"
            | "tsx"
            | "rs"
            | "s"
            | "asm"
            | "inc"
            | "cs"
            | "fs"
            | "ml"
            | "html"
            | "json"
            | "yaml"
            | "yml"
            | "php"
            | "sql"
            | "ex"
            | "f"
            | "for"
            | "pro"
            | "r"
            | "vim"
    )
}

fn count_detected(
    lang: &'static whichlang_rs::Language,
    data: &[u8],
) -> Option<(&'static str, Counts)> {
    let language = normalize(lang.name);
    match syntax_for(language) {
        Some(syntax) => Some((language, count_syntax(syntax, data, true))),
        None => {
            let c = whichlang_rs::count_lines(lang.name, data);
            Some((
                language,
                Counts {
                    code: c.code,
                    comments: c.comment,
                    blank: c.blank,
                    files: 1,
                },
            ))
        }
    }
}

pub(crate) fn count(path: &str, data: &[u8]) -> Option<(&'static str, Counts)> {
    let name = path.rsplit('/').next().unwrap();
    let data = data.strip_prefix(b"\xef\xbb\xbf").unwrap_or(data);
    if data.contains(&0) {
        return None;
    }
    // Detection never consults .gitattributes: every line of every
    // language counts, not only what the author left detectable.
    // That is the whichlang-rs all-lines mode, applied per file
    // because this scanner also reads Git packs without a checkout.
    if ambiguous(name)
        && let Some(lang) = detect_strict(path, data)
    {
        return count_detected(lang, data);
    }
    if let Some((language, syntax)) = by_name(name) {
        return Some((language, count_syntax(syntax, data, false)));
    }
    if extensionless(name)
        && let Some((language, syntax)) = shebang(data)
    {
        return Some((language, count_syntax(syntax, data, false)));
    }
    // Languages the table does not know, Blood and Wind included,
    // plus modelines and shebangs beyond the table above. An
    // unknown extension with a shebang stays uncounted, as before:
    // the name alone must claim a language, or have no extension.
    if !extensionless(name) && detect(path, None).is_none() {
        return None;
    }
    let lang = detect(path, Some(data))?;
    count_detected(lang, data)
}

fn count_syntax(syntax: Syntax, data: &[u8], shebang_is_comment: bool) -> Counts {
    let mut counts = Counts {
        files: 1,
        ..Counts::default()
    };
    let mut state = State::Code;
    for (index, raw) in data.split_inclusive(|&b| b == b'\n').enumerate() {
        let line = raw.strip_suffix(b"\n").unwrap_or(raw);
        let line = line.strip_suffix(b"\r").unwrap_or(line);
        let body = line.trim_ascii_start();
        if body.is_empty() {
            counts.blank += 1;
            if matches!(
                state,
                State::Quote {
                    multiline: false,
                    ..
                }
            ) {
                state = State::Code;
            }
        } else if index == 0
            && line.starts_with(b"#!/")
            && (shebang_is_comment || shebang(line).is_some())
        {
            counts.comments += 1;
        } else if is_code(syntax, line, body, &mut state) {
            counts.code += 1;
        } else {
            counts.comments += 1;
        }
    }
    counts
}

#[derive(Clone, Copy)]
enum State<'a> {
    Code,
    Block {
        nested: &'static [u8],
        end: &'static [u8],
        depth: usize,
    },
    Quote {
        end: &'a [u8],
        escape: u8,
        multiline: bool,
    },
    // Raw delimiters share the parameter from the opener: ]==], "## or )tag".
    Raw {
        first: u8,
        parameter: &'a [u8],
        last: &'static [u8],
        comment: bool,
    },
    Documentation(&'static [u8]),
}

fn is_code<'a>(syntax: Syntax, line: &'a [u8], body: &'a [u8], state: &mut State<'a>) -> bool {
    // Simple syntaxes cannot carry a comment or quoted token into another line.
    match syntax {
        Plain => return true,
        Hash => return body[0] != b'#',
        Slash => return !body.starts_with(b"//"),
        Ini => return !matches!(body[0], b'#' | b';'),
        Vim => return !matches!(body[0], b'"' | b'#'),
        Percent => return body[0] != b'%',
        Fortran => return body[0] != b'!',
        Nasm => return body[0] != b';',
        Batch => {
            return !(body.starts_with(b"::")
                || body
                    .split(|c| c.is_ascii_whitespace())
                    .next()
                    .unwrap()
                    .eq_ignore_ascii_case(b"rem"));
        }
        Autoconf => return !(body[0] == b'#' || body.starts_with(b"dnl")),
        _ => {}
    }
    if let State::Documentation(end) = *state {
        if directive(line, end) {
            *state = State::Code;
        }
        return false;
    }
    if matches!(state, State::Code) && line[0] == b'=' {
        if syntax == Ruby && directive(line, b"=begin") {
            *state = State::Documentation(b"=end");
            return false;
        }
        if syntax == Perl
            && line.get(1).is_some_and(u8::is_ascii_alphabetic)
            && !directive(line, b"=cut")
        {
            *state = State::Documentation(b"=cut");
            return false;
        }
    }

    let mut code = false;
    let mut rest = body;
    while let Some(&b) = rest.first() {
        match *state {
            State::Code => {
                if b.is_ascii_whitespace() {
                    rest = rest.trim_ascii_start();
                    continue;
                }
                let offset = line.len() - rest.len();
                let previous = if offset == 0 { b' ' } else { line[offset - 1] };
                match opener(syntax, rest, previous) {
                    Token::Comment => return code,
                    Token::Start(next, len) => {
                        code |= matches!(
                            next,
                            State::Quote { .. } | State::Raw { comment: false, .. }
                        );
                        *state = next;
                        rest = &rest[len..];
                    }
                    Token::Code => {
                        code = true;
                        let skip = if b == b'\\'
                            && matches!(syntax, Shell | Elisp | Lisp)
                            && rest.len() > 1
                        {
                            2
                        } else {
                            1
                        };
                        rest = &rest[skip..];
                        // No more whitespace checks needed once this line contains code.
                        while let Some(&c) = rest.first() {
                            if matches!(
                                c,
                                b'/' | b'-'
                                    | b'['
                                    | b'#'
                                    | b';'
                                    | b'<'
                                    | b'{'
                                    | b'('
                                    | b'r'
                                    | b'R'
                                    | b'"'
                                    | b'\''
                                    | b'`'
                                    | b'\\'
                            ) {
                                break;
                            }
                            rest = &rest[1..];
                        }
                    }
                }
            }
            State::Block { nested, end, depth } => {
                if rest.starts_with(end) {
                    *state = if depth == 1 {
                        State::Code
                    } else {
                        State::Block {
                            nested,
                            end,
                            depth: depth - 1,
                        }
                    };
                    rest = &rest[end.len()..];
                } else if !nested.is_empty() && rest.starts_with(nested) {
                    *state = State::Block {
                        nested,
                        end,
                        depth: depth + 1,
                    };
                    rest = &rest[nested.len()..];
                } else {
                    rest = &rest[1..];
                }
            }
            State::Quote { end, escape, .. } => {
                code = true;
                if b == escape {
                    if rest.len() == 1 {
                        return true;
                    } // escaped newline
                    rest = &rest[2..];
                } else if rest.starts_with(end) {
                    *state = State::Code;
                    rest = &rest[end.len()..];
                } else {
                    rest = &rest[1..];
                }
            }
            State::Raw {
                first,
                parameter,
                last,
                comment,
            } => {
                code |= !comment;
                if b == first
                    && rest[1..].starts_with(parameter)
                    && rest[1 + parameter.len()..].starts_with(last)
                {
                    *state = State::Code;
                    rest = &rest[1 + parameter.len() + last.len()..];
                } else {
                    rest = &rest[1..];
                }
            }
            State::Documentation(_) => unreachable!(),
        }
    }
    if matches!(
        state,
        State::Quote {
            multiline: false,
            ..
        }
    ) {
        *state = State::Code;
    }
    code
}

fn directive(line: &[u8], keyword: &[u8]) -> bool {
    line.starts_with(keyword) && line.get(keyword.len()).is_none_or(u8::is_ascii_whitespace)
}

enum Token<'a> {
    Code,
    Comment,
    Start(State<'a>, usize),
}

fn block(start: &'static [u8], end: &'static [u8], nested: bool) -> Token<'static> {
    Token::Start(
        State::Block {
            nested: if nested { start } else { b"" },
            end,
            depth: 1,
        },
        start.len(),
    )
}

fn bracket(input: &[u8], prefix: usize) -> Option<Token<'_>> {
    let tail = input.get(prefix..)?.strip_prefix(b"[")?;
    let n = tail.iter().take_while(|&&b| b == b'=').count();
    (tail.get(n) == Some(&b'[')).then(|| {
        Token::Start(
            State::Raw {
                first: b']',
                parameter: &tail[..n],
                last: b"]",
                comment: prefix != 0,
            },
            prefix + n + 2,
        )
    })
}

fn opener(syntax: Syntax, s: &[u8], previous: u8) -> Token<'_> {
    match s[0] {
        b'/' if syntax == FSharp && s.starts_with(b"//") => return Token::Comment,
        b'/' if matches!(
            syntax,
            C | Cpp | NestedC | Rust | Go | Js | Java | Kotlin | Php | Css | Sql | Asm | Nix
        ) =>
        {
            if s.starts_with(b"/*") {
                return block(
                    b"/*",
                    b"*/",
                    matches!(syntax, NestedC | Rust | Kotlin | Sql),
                );
            }
            if !matches!(syntax, Css | Sql | Nix) && s.starts_with(b"//") {
                return Token::Comment;
            }
        }
        b'-' if matches!(syntax, Lua | Sql | Haskell) && s.starts_with(b"--") => {
            if syntax == Lua {
                return bracket(s, 2).unwrap_or(Token::Comment);
            }
            return Token::Comment;
        }
        b'[' if matches!(syntax, Lua | Cmake) => return bracket(s, 0).unwrap_or(Token::Code),
        b'#' => match syntax {
            Cmake => return bracket(s, 1).unwrap_or(Token::Comment),
            Nim if s.starts_with(b"##[") => return block(b"##[", b"]##", true),
            Nim if s.starts_with(b"#[") => return block(b"#[", b"]#", true),
            Lisp if s.starts_with(b"#|") => return block(b"#|", b"|#", true),
            Julia if s.starts_with(b"#=") => return block(b"#=", b"=#", true),
            Shell
                if !previous.is_ascii_whitespace()
                    && !matches!(previous, b';' | b'(' | b')' | b'|' | b'&') =>
            {
                return Token::Code;
            }
            Asm | Php | Shell | Python | Perl | Ruby | Nim | PowerShell | Julia | Toml | Nix => {
                return Token::Comment;
            }
            _ => {}
        },
        b';' if matches!(syntax, Elisp | Lisp) => return Token::Comment,
        b'<' if syntax == Html && s.starts_with(b"<!--") => return block(b"<!--", b"-->", false),
        b'<' if syntax == PowerShell && s.starts_with(b"<#") => return block(b"<#", b"#>", false),
        b'{' if syntax == Haskell && s.starts_with(b"{-") => return block(b"{-", b"-}", true),
        b'(' if matches!(syntax, Ocaml | FSharp) && s.starts_with(b"(*") => {
            return block(b"(*", b"*)", true);
        }
        b'r' if syntax == Rust => {
            let n = s[1..].iter().take_while(|&&b| b == b'#').count();
            if s.get(1 + n) == Some(&b'"') {
                return Token::Start(
                    State::Raw {
                        first: b'"',
                        parameter: &s[1..1 + n],
                        last: b"",
                        comment: false,
                    },
                    n + 2,
                );
            }
        }
        b'R' if syntax == Cpp && s.starts_with(b"R\"") => {
            let n = s[2..]
                .iter()
                .take(16)
                .take_while(|&&b| !b.is_ascii_whitespace() && !matches!(b, b'(' | b')' | b'\\'))
                .count();
            if s.get(2 + n) == Some(&b'(') {
                return Token::Start(
                    State::Raw {
                        first: b')',
                        parameter: &s[2..2 + n],
                        last: b"\"",
                        comment: false,
                    },
                    n + 3,
                );
            }
        }
        b'"' | b'\'' | b'`' => {
            let q = s[0];
            if syntax == Html && previous != b'=' {
                return Token::Code;
            }
            if syntax == Cpp && q == b'\'' && previous.is_ascii_digit() {
                return Token::Code;
            }
            if syntax == Nix && q == b'\'' {
                return if s.starts_with(b"''") {
                    Token::Start(
                        State::Quote {
                            end: b"''",
                            escape: 0,
                            multiline: true,
                        },
                        2,
                    )
                } else {
                    Token::Code
                };
            }
            if q == b'`' && !matches!(syntax, Go | Js | Shell | Ruby | Perl | Php) {
                return Token::Code;
            }
            if q == b'\''
                && (matches!(syntax, Cmake | Lisp | Elisp | Haskell | Ocaml)
                    || (syntax == Rust && s.get(2) != Some(&q) && s.get(1) != Some(&b'\\')))
            {
                return Token::Code;
            }
            let triple = matches!(syntax, Python | Toml | Nim | Java | Kotlin | Julia)
                && s.get(1) == Some(&q)
                && s.get(2) == Some(&q);
            let multiline = triple
                || q == b'`'
                || matches!(
                    syntax,
                    Rust | Shell
                        | Perl
                        | Ruby
                        | Php
                        | Cmake
                        | Elisp
                        | Lisp
                        | PowerShell
                        | Sql
                        | Ocaml
                        | Julia
                        | Html
                        | Nix
                );
            let escape = match (syntax, q) {
                (Go, b'`') | (Shell | Toml | PowerShell, b'\'') | (Html, _) => 0,
                (PowerShell, _) => b'`',
                (Kotlin | Nim, _) if triple => 0,
                _ => b'\\',
            };
            let len = if triple { 3 } else { 1 };
            return Token::Start(
                State::Quote {
                    end: &s[..len],
                    escape,
                    multiline,
                },
                len,
            );
        }
        _ => {}
    }
    Token::Code
}

#[cfg(test)]
mod tests {
    use super::*;

    fn check(path: &str, data: &str, code: u64, comments: u64, blank: u64) {
        let (_, actual) =
            count(path, data.as_bytes()).unwrap_or_else(|| panic!("unrecognized {path}"));
        assert_eq!(
            actual,
            Counts {
                code,
                comments,
                blank,
                files: 1
            },
            "{path}: {data:?}"
        );
    }

    #[test]
    fn physical_lines() {
        check("a.rs", "", 0, 0, 0);
        check("a.rs", "\n", 0, 0, 1);
        check("a.rs", "\u{feff}// only\r\n\t\r\nlet x = 3;\r\n", 1, 1, 1);
        check("a.rs", "foo\n\n\nbar\n  ", 2, 0, 3);
        check("a.c", "/* comment\r\n  \r\nunterminated", 0, 2, 1);
        check("a.json", "// not JSON comments\n\n{}", 2, 0, 1);
        check("a.csv", "name,value\n\nx,1", 2, 0, 1);
        assert_eq!(count("a.c", b"x\n\xff").unwrap().1.code, 2);
        assert_eq!(count("a.c", b"x\n\0"), None);
    }

    #[test]
    fn names_extensions_and_interpreters() {
        for (name, text, lang) in [
            ("src/CMakeLists.txt", "# build", "CMake"),
            ("Makefile", "# build", "Makefile"),
            ("foo.C", "// C++", "C++"),
            ("x.h.in", "// template", "C"),
            ("x.GLSL", "// shader", "GLSL"),
            ("meson.build", "# hi", "Meson"),
            ("bin.v2/neofetch", "#!/usr/bin/env bash", "Shell"),
            ("pfetch", "#!/bin/sh -e", "Shell"),
            ("cowsay", "#!/usr/bin/perl -w", "Perl"),
            ("tool", "#!/usr/bin/env -S python3.12 -u", "Python"),
            ("tool", "#!/usr/bin/env node", "JavaScript"),
        ] {
            assert!(candidate(name));
            assert_eq!(count(name, text.as_bytes()).unwrap().0, lang);
            check(name, text, 0, 1, 0);
        }
        check("tool", "#!/usr/bin/env node\nrun()", 1, 1, 0);
        check("lib.rs", "#![no_std]", 1, 0, 0);
        for name in ["README.md", "notes.txt", "docs/manual.rst", "a.bin"] {
            assert!(!candidate(name));
            assert_eq!(count(name, b"#!/bin/sh"), None);
        }
        assert_eq!(count("LICENSE", b"License"), None);
        assert_eq!(count("run", b"#!/usr/bin/env unknown python"), None);
    }

    #[test]
    fn whichlang_detection() {
        // Overlay languages upstream Linguist does not know.
        for (name, lang) in [("main.blood", "Blood"), ("app.wnd", "Wind")] {
            assert!(candidate(name));
            assert_eq!(count(name, b"// hi\ncode\n").unwrap().0, lang);
            check(name, "// hi\ncode\n", 1, 1, 0);
        }
        // Ambiguous extensions resolve by content.
        assert_eq!(count("a.h", b"#include <vector>\n").unwrap().0, "C++");
        assert_eq!(count("a.h", b"int f(void);\n").unwrap().0, "C");
        assert_eq!(count("a.m", b"% note\nx = 1;\n").unwrap().0, "MATLAB");
        assert_eq!(
            count("a.m", b"#import <Foundation/Foundation.h>\n")
                .unwrap()
                .0,
            "Objective-C"
        );
        assert_eq!(count("a.pl", b"foo :- bar.\n").unwrap().0, "Prolog");
        assert_eq!(count("a.pl", b"use strict;\n").unwrap().0, "Perl");
        // No heuristic evidence keeps the table default.
        assert_eq!(count("a.pl", b"print 1\n").unwrap().0, "Perl");
        // Languages outside the table.
        assert!(candidate("token.sol"));
        assert_eq!(
            count("token.sol", b"// hi\ncontract C {}\n").unwrap().0,
            "Solidity"
        );
        check("token.sol", "// hi\ncontract C {}\n", 1, 1, 0);
    }

    #[test]
    fn line_comments_are_not_code() {
        for (path, marker) in [
            ("a.c", "//"),
            ("a.zig", "//"),
            ("a.py", "#"),
            ("a.sh", "#"),
            ("a.yml", "#"),
            ("a.vim", "\""),
            ("a.vim", "#"),
            ("a.el", ";"),
            ("a.asm", ";"),
            ("a.s", "#"),
            ("a.ini", ";"),
            ("a.ini", "#"),
            ("a.sql", "--"),
            ("a.lua", "--"),
            ("a.hs", "--"),
            ("a.erl", "%"),
            ("a.f90", "!"),
            ("a.cmd", "::"),
            ("a.bat", "rEm"),
            ("a.m4", "dnl"),
            ("a.ps1", "#"),
            ("a.php", "#"),
            ("a.fs", "//"),
            ("a.nim", "##"),
        ] {
            check(
                path,
                &format!("  {marker} note\nx {marker} note\n\t\n"),
                1,
                1,
                1,
            );
        }
    }

    #[test]
    fn block_comments_mixed_and_blank() {
        for (path, open, close) in [
            ("a.c", "/*", "*/"),
            ("a.css", "/*", "*/"),
            ("a.html", "<!--", "-->"),
            ("a.lua", "--[[", "]]"),
            ("a.lua", "--[==[", "]==]"),
            ("a.cmake", "#[=[", "]=]"),
            ("a.ps1", "<#", "#>"),
            ("a.nix", "/*", "*/"),
        ] {
            check(
                path,
                &format!("x {open}\n  \ninside\n{close} x\n{open}x{close}  {open}{close}"),
                2,
                2,
                1,
            );
        }
        check("a.c", "/* x /* y */ int a;\n// /*\nint b;", 2, 1, 0);
        check("a.lua", "--[=[ x\n]]\n]=] -- hi\nlocal n", 1, 3, 0);
        check("a.rb", "=begin\nfoo\n=end\nputs 1", 1, 3, 0);
        check("a.pl", "=head1 TITLE\n\ntext\n=cut\nprint 1", 1, 3, 1);
    }

    #[test]
    fn nested_blocks() {
        for (path, open, close) in [
            ("a.rs", "/*", "*/"),
            ("a.kt", "/*", "*/"),
            ("a.nim", "#[", "]#"),
            ("a.nim", "##[", "]##"),
            ("a.scm", "#|", "|#"),
            ("a.jl", "#=", "=#"),
            ("a.hs", "{-", "-}"),
            ("a.ml", "(*", "*)"),
        ] {
            check(
                path,
                &format!("{open}\n{open} x {close}\nstill comment\n{close} x"),
                1,
                3,
                0,
            );
        }
    }

    #[test]
    fn quotes_escapes_and_multiline_strings() {
        check(
            "a.c",
            "\"a\\\"/*\"; // x\nx;\n'\"'; /*\ncomment\n*/",
            3,
            2,
            0,
        );
        check(
            "a.c",
            "\"text\\\r\n// not comment\";\r\n// comment",
            2,
            1,
            0,
        );
        check(
            "a.rs",
            "fn f<'a>() { /*\ncomment\n*/ }\nlet x = r##\"\n\"#\n// raw\n\"##;\n// comment",
            6,
            2,
            0,
        );
        check("a.cpp", "R\"tag(\n// raw\n)tag\";\n// real", 3, 1, 0);
        check("a.go", "s := `\n// literal\n\\`\n// end", 3, 1, 0);
        check("a.js", "`a\\`\n// x\n`\n// y", 3, 1, 0);
        check("a.py", "\"\"\"doc\n\n# string\n\"\"\"\n# real", 3, 1, 1);
        check("a.toml", "a = '''\n# literal\n'''\n# note", 3, 1, 0);
        check("a.java", "\"\"\"\n// text\n\"\"\";\n// real", 3, 1, 0);
        check("a.lua", "s = [=[\n-- string\n]=]\n-- real", 3, 1, 0);
        check("a.cmake", "set(v [[\n# string\n]])\n# real", 3, 1, 0);
        check("a.sh", "echo $# 'a\n# string\n' # don't\n# real", 3, 1, 0);
        check("a.el", "(print \"a\\\"\n; text\n\")\n; comment", 3, 1, 0);
        check(
            "a.html",
            "<p title=\"<!--\">it's <!--\ncomment\n-->x</p>",
            2,
            1,
            0,
        );
        check("a.sql", "SELECT '--\n-- literal\n';\n-- real", 3, 1, 0);
    }
}
