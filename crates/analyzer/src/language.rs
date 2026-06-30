use std::collections::HashMap;
use once_cell::sync::Lazy;

/// Maps file extensions to programming languages.
pub static EXTENSION_MAP: Lazy<HashMap<&'static str, &'static str>> = Lazy::new(|| {
    let mut m = HashMap::new();
    // Languages
    m.insert("rs", "Rust");
    m.insert("go", "Go");
    m.insert("py", "Python");
    m.insert("js", "JavaScript");
    m.insert("jsx", "JavaScript");
    m.insert("ts", "TypeScript");
    m.insert("tsx", "TypeScript");
    m.insert("java", "Java");
    m.insert("kt", "Kotlin");
    m.insert("kts", "Kotlin");
    m.insert("scala", "Scala");
    m.insert("c", "C");
    m.insert("h", "C");
    m.insert("cpp", "C++");
    m.insert("cc", "C++");
    m.insert("cxx", "C++");
    m.insert("hpp", "C++");
    m.insert("hxx", "C++");
    m.insert("cs", "C#");
    m.insert("fs", "F#");
    m.insert("rb", "Ruby");
    m.insert("php", "PHP");
    m.insert("swift", "Swift");
    m.insert("m", "Objective-C");
    m.insert("mm", "Objective-C++");
    m.insert("dart", "Dart");
    m.insert("lua", "Lua");
    m.insert("pl", "Perl");
    m.insert("r", "R");
    m.insert("jl", "Julia");
    m.insert("ex", "Elixir");
    m.insert("exs", "Elixir");
    m.insert("erl", "Erlang");
    m.insert("clj", "Clojure");
    m.insert("cljs", "ClojureScript");
    m.insert("hs", "Haskell");
    m.insert("ml", "OCaml");
    m.insert("nim", "Nim");
    m.insert("zig", "Zig");
    m.insert("v", "V");
    m.insert("cr", "Crystal");
    m.insert("d", "D");
    m.insert("pas", "Pascal");
    m.insert("pp", "Pascal");
    m.insert("vb", "Visual Basic");
    m.insert("bas", "BASIC");
    m.insert("f", "Fortran");
    m.insert("f90", "Fortran");
    m.insert("sh", "Shell");
    m.insert("bash", "Shell");
    m.insert("zsh", "Shell");
    m.insert("fish", "Shell");
    m.insert("ps1", "PowerShell");
    m.insert("bat", "Batch");
    m.insert("cmd", "Batch");
    m.insert("sql", "SQL");
    m.insert("graphql", "GraphQL");
    m.insert("gql", "GraphQL");
    m.insert("proto", "Protocol Buffers");
    m.insert("thrift", "Thrift");
    // Web
    m.insert("html", "HTML");
    m.insert("htm", "HTML");
    m.insert("css", "CSS");
    m.insert("scss", "SCSS");
    m.insert("sass", "Sass");
    m.insert("less", "Less");
    m.insert("vue", "Vue");
    m.insert("svelte", "Svelte");
    m.insert("astro", "Astro");
    // Config
    m.insert("json", "JSON");
    m.insert("yaml", "YAML");
    m.insert("yml", "YAML");
    m.insert("toml", "TOML");
    m.insert("ini", "INI");
    m.insert("cfg", "INI");
    m.insert("conf", "INI");
    m.insert("env", "Environment");
    m.insert("xml", "XML");
    m.insert("gradle", "Gradle");
    m.insert("cmake", "CMake");
    m.insert("Dockerfile", "Docker");
    m.insert("makefile", "Makefile");
    // Docs
    m.insert("md", "Markdown");
    m.insert("markdown", "Markdown");
    m.insert("rst", "reStructuredText");
    m.insert("txt", "Plain Text");
    m.insert("tex", "LaTeX");
    m.insert("adoc", "AsciiDoc");
    m.insert("org", "Org Mode");
    // Data
    m.insert("csv", "CSV");
    m.insert("tsv", "TSV");
    m.insert("parquet", "Parquet");
    m
});

/// Maps file extensions to FileType classification.
pub static FILE_TYPE_MAP: Lazy<HashMap<&'static str, fi_core::FileType>> = Lazy::new(|| {
    let mut m = HashMap::new();
    
    // Code extensions
    let code_exts = [
        "rs", "go", "py", "js", "jsx", "ts", "tsx", "java", "kt", "kts",
        "scala", "c", "h", "cpp", "cc", "cxx", "hpp", "hxx", "cs", "fs",
        "rb", "php", "swift", "m", "mm", "dart", "lua", "pl", "r", "jl",
        "ex", "exs", "erl", "clj", "cljs", "hs", "ml", "nim", "zig", "v",
        "cr", "d", "pas", "pp", "vb", "bas", "f", "f90", "f", "f",
        "asm", "s", "sh", "bash", "zsh", "fish", "ps1", "sql",
        "graphql", "gql", "proto", "vue", "svelte", "astro",
    ];
    for ext in code_exts {
        m.insert(ext, fi_core::FileType::Code);
    }

    // Document extensions
    let doc_exts = ["md", "markdown", "rst", "txt", "tex", "adoc", "org", "html", "htm"];
    for ext in doc_exts {
        m.insert(ext, fi_core::FileType::Document);
    }

    // Config extensions
    let config_exts = [
        "json", "yaml", "yml", "toml", "ini", "cfg", "conf", "env",
        "xml", "gradle", "cmake", "bat", "cmd",
    ];
    for ext in config_exts {
        m.insert(ext, fi_core::FileType::Config);
    }

    // Image extensions
    let image_exts = [
        "png", "jpg", "jpeg", "gif", "bmp", "ico", "svg", "webp",
        "tiff", "tif", "psd", "ai", "sketch", "fig",
    ];
    for ext in image_exts {
        m.insert(ext, fi_core::FileType::Image);
    }

    // Data extensions
    let data_exts = ["csv", "tsv", "parquet", "db", "sqlite", "sqlite3"];
    for ext in data_exts {
        m.insert(ext, fi_core::FileType::Data);
    }

    m
});

/// Detect framework from file content and path patterns.
pub fn detect_frameworks(path: &str, content: &str) -> Vec<String> {
    let mut frameworks = Vec::new();
    let path_lower = path.to_lowercase();
    let content_lower = content.to_lowercase();

    // Rust
    if path_lower.ends_with("cargo.toml") {
        if content_lower.contains("tokio") {
            frameworks.push("Tokio".into());
        }
        if content_lower.contains("axum") {
            frameworks.push("Axum".into());
        }
        if content_lower.contains("actix") {
            frameworks.push("Actix".into());
        }
        if content_lower.contains("rocket") {
            frameworks.push("Rocket".into());
        }
        if content_lower.contains("tauri") {
            frameworks.push("Tauri".into());
        }
        if content_lower.contains("serde") {
            frameworks.push("Serde".into());
        }
        if content_lower.contains("sqlx") {
            frameworks.push("SQLx".into());
        }
    }

    // JavaScript/TypeScript
    if path_lower.ends_with("package.json") {
        if content_lower.contains("\"react\"") {
            frameworks.push("React".into());
        }
        if content_lower.contains("\"svelte\"") || content_lower.contains("\"@sveltejs/kit\"") {
            frameworks.push("SvelteKit".into());
        }
        if content_lower.contains("\"vue\"") {
            frameworks.push("Vue".into());
        }
        if content_lower.contains("\"next\"") {
            frameworks.push("Next.js".into());
        }
        if content_lower.contains("\"express\"") {
            frameworks.push("Express".into());
        }
        if content_lower.contains("@angular") {
            frameworks.push("Angular".into());
        }
        if content_lower.contains("vite") {
            frameworks.push("Vite".into());
        }
        if content_lower.contains("tailwindcss") {
            frameworks.push("Tailwind CSS".into());
        }
    }

    // Python
    if path_lower.ends_with("requirements.txt") || path_lower.ends_with("pyproject.toml") {
        if content_lower.contains("django") {
            frameworks.push("Django".into());
        }
        if content_lower.contains("flask") {
            frameworks.push("Flask".into());
        }
        if content_lower.contains("fastapi") {
            frameworks.push("FastAPI".into());
        }
        if content_lower.contains("pandas") {
            frameworks.push("Pandas".into());
        }
        if content_lower.contains("torch") {
            frameworks.push("PyTorch".into());
        }
        if content_lower.contains("tensorflow") {
            frameworks.push("TensorFlow".into());
        }
    }

    // Go
    if path_lower.ends_with("go.mod") {
        if content_lower.contains("gin") {
            frameworks.push("Gin".into());
        }
        if content_lower.contains("echo") {
            frameworks.push("Echo".into());
        }
        if content_lower.contains("fiber") {
            frameworks.push("Fiber".into());
        }
    }

    frameworks.dedup();
    frameworks
}

/// Detect if a file is a test file based on naming conventions.
pub fn is_test_file(path: &str) -> bool {
    let path_lower = path.to_lowercase();
    let file_name = std::path::Path::new(&path_lower)
        .file_stem()
        .map(|s| s.to_string_lossy().into_owned())
        .unwrap_or_default();

    file_name.starts_with("test_")
        || file_name.ends_with("_test")
        || file_name.ends_with(".test")
        || file_name.ends_with(".spec")
        || file_name.starts_with("spec_")
        || file_name.ends_with("_spec")
}

/// Detect if a file is documentation.
pub fn is_doc_file(path: &str) -> bool {
    let path_lower = path.to_lowercase();
    let file_name = std::path::Path::new(&path_lower)
        .file_name()
        .map(|s| s.to_string_lossy().into_owned())
        .unwrap_or_default();

    file_name == "readme.md"
        || file_name == "readme.txt"
        || file_name == "readme"
        || file_name == "contributing.md"
        || file_name == "changelog.md"
        || file_name == "license"
        || file_name == "license.md"
        || file_name.starts_with("docs/")
}
