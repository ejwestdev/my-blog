use pulldown_cmark::{html, CodeBlockKind, Event, Parser, Tag, TagEnd};
use serde::Deserialize;
use std::env;
use std::fmt::Write;
use std::fs;
use std::path::Path;
use syntect::easy::HighlightLines;
use syntect::highlighting::ThemeSet;
use syntect::html::{
    append_highlighted_html_for_styled_line, start_highlighted_html_snippet, IncludeBackground,
};
use syntect::parsing::SyntaxSet;
use syntect::util::LinesWithEndings;

#[derive(Deserialize)]
struct PostFrontmatter {
    title: String,
    date: String,
}

#[derive(Deserialize)]
struct ProjectFrontmatter {
    title: String,
    #[serde(default)]
    link: Option<String>,
    order: i32,
    description: String,
}

struct RenderedPost {
    id: i32,
    title: String,
    date: String,
    html: String,
}

struct RenderedProject {
    slug: String,
    title: String,
    link: Option<String>,
    order: i32,
    description: String,
    html: String,
}

fn split_frontmatter(source: &str) -> (&str, &str) {
    let parts: Vec<&str> = source.splitn(3, "---").collect();
    assert!(parts.len() == 3, "Missing frontmatter delimiters");
    (parts[1].trim(), parts[2].trim())
}

fn highlight_code(code: &str, lang: &str, ss: &SyntaxSet, ts: &ThemeSet) -> String {
    let theme = &ts.themes["base16-ocean.dark"];
    let syntax = ss
        .find_syntax_by_token(&lang.to_lowercase())
        .unwrap_or_else(|| ss.find_syntax_plain_text());

    let mut h = HighlightLines::new(syntax, theme);
    let (mut out, _) = start_highlighted_html_snippet(theme);

    for line in LinesWithEndings::from(code) {
        let regions = h
            .highlight_line(line, ss)
            .unwrap_or_else(|e| panic!("Failed to highlight code block: {e}"));
        append_highlighted_html_for_styled_line(&regions[..], IncludeBackground::No, &mut out)
            .unwrap_or_else(|e| panic!("Failed to write highlighted code: {e}"));
    }
    out.push_str("</pre>\n");
    out
}

fn render_markdown(md: &str, ss: &SyntaxSet, ts: &ThemeSet) -> String {
    let mut html_output = String::new();
    let mut events = Parser::new(md);
    while let Some(event) = events.next() {
        match event {
            Event::Start(Tag::CodeBlock(kind)) => {
                let lang = match kind {
                    CodeBlockKind::Fenced(info) => info
                        .split(',')
                        .next()
                        .unwrap_or_default()
                        .trim()
                        .to_string(),
                    CodeBlockKind::Indented => String::new(),
                };

                let mut code = String::new();
                for e in events.by_ref() {
                    match e {
                        Event::End(TagEnd::CodeBlock) => break,
                        Event::Text(t) | Event::Html(t) => code.push_str(&t),
                        _ => {}
                    }
                }
                html_output.push_str(&highlight_code(&code, &lang, ss, ts));
            }
            other => html::push_html(&mut html_output, std::iter::once(other)),
        }
    }
    html_output
}

fn load_posts(dir: &Path, ss: &SyntaxSet, ts: &ThemeSet) -> Vec<RenderedPost> {
    let mut posts = Vec::new();
    let entries = fs::read_dir(dir).unwrap_or_else(|e| panic!("Failed to read {}: {e}", dir.display()));

    for entry in entries {
        let path = entry.expect("Failed to read directory entry").path();
        if !path.is_file() || path.extension().and_then(|e| e.to_str()) != Some("md") {
            continue;
        }
        println!("cargo:rerun-if-changed={}", path.display());

        let name = path
            .file_name()
            .and_then(|n| n.to_str())
            .expect("Non-UTF-8 blog filename");
        let (id_str, _) = name
            .split_once('-')
            .unwrap_or_else(|| panic!("Blog filename missing id prefix: {name}"));
        let id: i32 = id_str
            .parse()
            .unwrap_or_else(|e| panic!("Invalid blog id in {name}: {e}"));

        let source = fs::read_to_string(&path)
            .unwrap_or_else(|e| panic!("Failed to read {}: {e}", path.display()));
        let (fm_str, md_body) = split_frontmatter(&source);
        let fm: PostFrontmatter = toml::from_str(fm_str)
            .unwrap_or_else(|e| panic!("Invalid frontmatter in post {id}: {e}"));

        posts.push(RenderedPost {
            id,
            title: fm.title,
            date: fm.date,
            html: render_markdown(md_body, ss, ts),
        });
    }

    posts.sort_by_key(|p| p.id);
    posts
}

fn load_projects(dir: &Path, ss: &SyntaxSet, ts: &ThemeSet) -> Vec<RenderedProject> {
    let mut projects = Vec::new();
    let entries = fs::read_dir(dir).unwrap_or_else(|e| panic!("Failed to read {}: {e}", dir.display()));

    for entry in entries {
        let path = entry.expect("Failed to read directory entry").path();
        if !path.is_file() || path.extension().and_then(|e| e.to_str()) != Some("md") {
            continue;
        }
        println!("cargo:rerun-if-changed={}", path.display());

        let slug = path
            .file_stem()
            .and_then(|s| s.to_str())
            .expect("Non-UTF-8 project filename")
            .to_string();

        let source = fs::read_to_string(&path)
            .unwrap_or_else(|e| panic!("Failed to read {}: {e}", path.display()));
        let (fm_str, md_body) = split_frontmatter(&source);
        let fm: ProjectFrontmatter = toml::from_str(fm_str)
            .unwrap_or_else(|e| panic!("Invalid frontmatter in project {slug}: {e}"));

        projects.push(RenderedProject {
            slug,
            title: fm.title,
            link: fm.link,
            order: fm.order,
            description: fm.description,
            html: render_markdown(md_body, ss, ts),
        });
    }

    projects.sort_by_key(|p| p.order);
    projects
}

fn main() {
    println!("cargo:rerun-if-changed=content/blog");
    println!("cargo:rerun-if-changed=content/projects");

    let ss = SyntaxSet::load_defaults_newlines();
    let ts = ThemeSet::load_defaults();

    let posts = load_posts(Path::new("content/blog"), &ss, &ts);
    let projects = load_projects(Path::new("content/projects"), &ss, &ts);

    let mut out = String::new();

    writeln!(out, "pub static POSTS: &[BlogPost] = &[").unwrap();
    for post in &posts {
        writeln!(
            out,
            "    BlogPost {{ id: {}, title: {:?}, date: {:?}, html: {:?} }},",
            post.id, post.title, post.date, post.html
        )
        .unwrap();
    }
    writeln!(out, "];").unwrap();

    writeln!(out, "pub static PROJECTS: &[Project] = &[").unwrap();
    for project in &projects {
        let link = match &project.link {
            Some(url) => format!("Some({url:?})"),
            None => "None".to_string(),
        };
        writeln!(
            out,
            "    Project {{ slug: {:?}, title: {:?}, link: {}, order: {}, description: {:?}, html: {:?} }},",
            project.slug, project.title, link, project.order, project.description, project.html
        )
        .unwrap();
    }
    writeln!(out, "];").unwrap();

    let out_dir = env::var("OUT_DIR").expect("OUT_DIR not set");
    let dest = Path::new(&out_dir).join("generated_content.rs");
    fs::write(&dest, out).unwrap_or_else(|e| panic!("Failed to write {}: {e}", dest.display()));
}
