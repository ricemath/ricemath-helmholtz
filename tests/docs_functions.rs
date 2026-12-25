//! Acceptance checks for the detailed public-function reading guide.

mod tool_present;
use tool_present::tool_present;

use std::collections::BTreeSet;
use std::process::Command;

const PAGE: &str = include_str!("../docs/pages/functions.md");

fn sections(page: &str) -> Vec<(&str, &str)> {
    page.split("\n### ")
        .skip(1)
        .map(|section| {
            let (name, body) = section.split_once('\n').unwrap();
            let body = body.split("\n## ").next().unwrap();
            (name, body)
        })
        .collect()
}

fn paragraph<'a>(body: &'a str, label: &str) -> &'a str {
    body.split_once(&format!("**{label}:** "))
        .map_or("", |(_, rest)| rest.split("\n\n").next().unwrap())
}

fn detail_faults(page: &str) -> Vec<String> {
    let mut faults = Vec::new();
    for (name, body) in sections(page) {
        let mut remaining = body;
        for label in [
            "In plain words",
            "More detail",
            "How it fits",
            "Inputs",
            "Result",
            "It fails when",
            "Method",
        ] {
            let marker = format!("**{label}:**");
            if let Some((_, rest)) = remaining.split_once(&marker) {
                remaining = rest;
            } else {
                faults.push(format!("{name}: missing or misplaced {label}"));
            }
        }
        for (label, lo, hi) in [("More detail", 2, 6), ("How it fits", 1, 3)] {
            let text = paragraph(body, label);
            // Prose sentences end in a full stop followed by whitespace or paragraph end.
            let count = text.matches(". ").count() + usize::from(text.ends_with('.'));
            if !(lo..=hi).contains(&count) {
                faults.push(format!("{name}: {label} has {count} sentences"));
            }
        }
        if !paragraph(body, "More detail").contains("](https://en.wikipedia.org/wiki/") {
            faults.push(format!("{name}: no method reading link"));
        }
    }
    faults
}

#[test]
fn cover_every_public_function_and_keep_language_pages_synchronized() {
    if !tool_present("python3", "--version") {
        return;
    }
    // Given the public inventory, when the page is checked, then every function has the required fields.
    let output = Command::new("python3")
        .args(["-I", "tools/check_pages.py"])
        .current_dir(env!("CARGO_MANIFEST_DIR"))
        .output()
        .unwrap();
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stdout)
    );
    assert!(sections(PAGE).len() >= 77);
    let faults = detail_faults(PAGE);
    assert!(faults.is_empty(), "{}", faults.join("\n"));
}

#[test]
fn missing_reordered_and_empty_explanations_are_rejected() {
    // Given a broken section, when validated, then the checker identifies missing detail or wrong order.
    let good = "\n### sample\n\n**In plain words:** A result.\n\n\
**More detail:** Two sentences. A [method](https://en.wikipedia.org/wiki/Addition).\n\n\
**How it fits:** Use [other](#other).\n\n**Inputs:** None.\n\n**Result:** Zero.\n\n\
**It fails when:** Never.\n\n**Method:** A sum.\n";
    assert_eq!(detail_faults(good), Vec::<String>::new());
    for broken in [
        good.replace("**More detail:**", "**Missing:**"),
        good.replace("**How it fits:**", "**Missing:**"),
        good.replace(
            "Two sentences. A [method](https://en.wikipedia.org/wiki/Addition).",
            "",
        ),
        good.replace("**More detail:**", "**How it fits:**")
            .replace("**How it fits:** Use", "**More detail:** Use"),
    ] {
        assert_ne!(detail_faults(&broken), Vec::<String>::new());
    }
}

fn anchor(heading: &str) -> String {
    heading
        .chars()
        .filter(|c| c.is_alphanumeric() || matches!(c, '_' | '-' | ' '))
        .flat_map(char::to_lowercase)
        .map(|c| if c == ' ' { '-' } else { c })
        .collect()
}

#[test]
fn navigate_between_related_functions_and_resolve_anchors() {
    // Given related-call paragraphs, when following a link, then it names a different existing function.
    let functions: BTreeSet<String> = sections(PAGE)
        .iter()
        .map(|(name, _)| anchor(name))
        .collect();
    let headings: BTreeSet<String> = PAGE
        .lines()
        .filter(|line| line.starts_with('#'))
        .map(|line| anchor(line.trim_start_matches('#').trim()))
        .collect();
    for (name, body) in sections(PAGE) {
        let links: Vec<&str> = paragraph(body, "How it fits")
            .split("](#")
            .skip(1)
            .map(|rest| rest.split(')').next().unwrap())
            .collect();
        assert!(
            links
                .iter()
                .any(|link| functions.contains(*link) && **link != anchor(name)),
            "{name}"
        );
    }
    for link in PAGE.split("](#").skip(1) {
        let target = link.split(')').next().unwrap();
        assert!(headings.contains(target), "missing anchor {target}");
    }
}

#[test]
fn complete_the_page_vocabulary() {
    // Given numerical and physical terms, when first introduced, then a linked glossary explains them.
    let glossary = PAGE
        .split("## Words to know\n")
        .nth(1)
        .unwrap()
        .split("\n## ")
        .next()
        .unwrap();
    for term in [
        "Chain rule",
        "Product rule",
        "Rounding",
        "Cancellation",
        "Overflow",
        "Underflow",
        "Viscosity",
        "Thermal conductivity",
        "Sublimation",
        "Melting",
        "Mole fraction",
        "Lever rule",
        "Clausius-Clapeyron relation",
        "Fused multiply-add",
        "Correlation",
    ] {
        assert!(glossary.contains(&format!("[{term}]")), "missing {term}");
    }
    for line in glossary.lines().filter(|line| line.starts_with("- **")) {
        assert!(line.starts_with("- **["), "unlinked glossary entry: {line}");
    }
}

#[test]
fn reading_links_are_english_articles_without_citation_markup() {
    // Given the full page, when reading links are inspected, then they stay separate from source claims.
    assert!(!PAGE.contains("[Wikipedia]:"));
    assert!(!PAGE.contains("[^wikipedia"));
    let mut count = 0;
    for rest in PAGE.split("](https://en.wikipedia.org/wiki/").skip(1) {
        let title = rest.split(')').next().unwrap();
        assert!(!title.is_empty() && !title.contains(' ') && !title.contains('?'));
        count += 1;
    }
    assert!(count >= sections(PAGE).len());
}

#[test]
#[ignore = "Requires HTTPS access; run explicitly to check article responses with redirects"]
fn verify_function_reading_links_over_https() {
    if !tool_present("python3", "--version") {
        return;
    }
    // Given the page links, when fetched with redirects, then each returns an English article with HTTP 200.
    let script = r"
import concurrent.futures
import re
import urllib.request
from pathlib import Path
text = Path('docs/pages/functions.md').read_text()
text += '\n'.join(path.read_text() for path in Path('src').rglob('*.rs'))
# Balance parentheses because existing Markdown destinations contain article disambiguators.
urls = set()
for tail in text.split('](https://en.wikipedia.org/wiki/')[1:]:
    depth = 0
    title = ''
    for char in tail:
        if char == ')' and depth == 0:
            break
        depth += (char == '(') - (char == ')')
        title += char
    urls.add('https://en.wikipedia.org/wiki/' + title)
def check(url):
    request = urllib.request.Request(url, headers={'User-Agent': 'HelmholtzDocsLinkCheck/1.0'})
    try:
        with urllib.request.urlopen(request, timeout=4) as response:
            final = response.url
            assert response.status == 200, response.status
            assert final.startswith('https://en.wikipedia.org/wiki/'), final
            assert not re.search(r'[?&](action=edit|redlink=1)', final), final
        return None
    except Exception as error:
        return f'{url}: {error}'
with concurrent.futures.ThreadPoolExecutor(max_workers=16) as pool:
    errors = [error for error in pool.map(check, sorted(urls)) if error]
assert not errors, '\n'.join(errors)
print(f'{len(urls)} English article links returned HTTP 200 with redirects')
";
    let output = Command::new("python3")
        .args(["-I", "-c", script])
        .current_dir(env!("CARGO_MANIFEST_DIR"))
        .output()
        .unwrap();
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    print!("{}", String::from_utf8_lossy(&output.stdout));
}
