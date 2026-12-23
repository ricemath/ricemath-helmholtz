//! Checks of the overview of docs/pages/functions.md and of its drawings.

use ricemath_helmholtz::{Fluid, Ideal, Residual, state};
use std::fs;

fn read(path: &str) -> String {
    fs::read_to_string(format!("{}/{path}", env!("CARGO_MANIFEST_DIR"))).unwrap()
}

fn head(page: &str) -> &str {
    page.split("\n## Shared input rules").next().unwrap()
}

fn images() -> Vec<String> {
    let dir = format!("{}/docs/images", env!("CARGO_MANIFEST_DIR"));
    let mut names: Vec<String> = fs::read_dir(dir)
        .unwrap()
        .map(|e| e.unwrap().file_name().into_string().unwrap())
        .filter(|n| {
            std::path::Path::new(n)
                .extension()
                .is_some_and(|x| x == "svg")
        })
        .collect();
    names.sort();
    names
}

#[test]
fn plain_words_has_tasks_and_users() {
    let page = read("docs/pages/functions.md");
    let top = head(&page);
    let plain = top.split("## In plain words\n\n").nth(1).unwrap();
    let opening = plain.split("**What you can do with it:**").next().unwrap();
    let opening = opening.split_whitespace().collect::<Vec<_>>().join(" ");
    let sentences = opening.matches(". ").count() + usize::from(opening.trim_end().ends_with('.'));
    assert!(sentences <= 2, "{sentences} opening sentences");
    let tasks = plain.split("**What you can do with it:**").nth(1).unwrap();
    let (tasks, rest) = tasks.split_once("**Who uses it:**").unwrap();
    let n = tasks.lines().filter(|l| l.starts_with("- ")).count();
    assert!((3..=8).contains(&n), "{n} tasks");
    assert!(tasks.contains("](#state)"));
    let users = rest.split("**Main topics:**").next().unwrap();
    let u = users.lines().filter(|l| l.starts_with("- ")).count();
    assert!((2..=5).contains(&u), "{u} users");
}

#[test]
fn topics_link_to_wikipedia_and_sections_follow_order() {
    let page = read("docs/pages/functions.md");
    let topics = page.split("**Main topics:**").nth(1).unwrap();
    let topics = topics.split("**Worked example:**").next().unwrap();
    let bullets: Vec<&str> = topics.lines().filter(|l| l.starts_with("- ")).collect();
    assert!(bullets.len() >= 5);
    for b in bullets {
        assert!(b.contains("](https://en.wikipedia.org/wiki/"), "{b}");
    }
    let words = page.find("\n## Words to know").unwrap();
    let fit = page.find("\n## How the parts fit together").unwrap();
    let shared = page.find("\n## Shared input rules").unwrap();
    assert!(words < fit && fit < shared);
    let between = &page[fit..shared];
    assert!(between.contains("../images/call-order.svg"));
    for name in [
        "state",
        "density_pt",
        "saturation_t",
        "saturation_p",
        "flash_ph",
    ] {
        assert!(between.contains(&format!("](#{name})")), "{name}");
    }
}

#[test]
fn wikipedia_links_are_reading_aids_only() {
    let page = read("docs/pages/functions.md");
    let top = head(&page);
    let mut count = 0;
    for part in top.split("](https://en.wikipedia.org/wiki/").skip(1) {
        let title = part.split(')').next().unwrap();
        let title = if title.contains('(') {
            part.split("))").next().unwrap()
        } else {
            title
        };
        assert!(!title.is_empty() && !title.contains(' '), "{title}");
        count += 1;
    }
    assert!(count >= 15, "{count}");
    assert!(!page.contains("Wikipedia\n- ["), "no citation list");
}

#[test]
fn drawings_are_safe_and_accessible() {
    let names = images();
    assert!((1..=4).contains(&names.len()), "{names:?}");
    let page = read("docs/pages/functions.md");
    for name in names {
        let svg = read(&format!("docs/images/{name}"));
        assert!(svg.len() <= 40 * 1024);
        assert!(svg.contains("<title>") && svg.contains("<desc>"));
        let low = svg.to_lowercase();
        for bad in [
            "<script",
            "<style",
            "<image",
            "<foreignobject",
            "href",
            "@font-face",
            "<use",
            "url(",
        ] {
            assert!(!low.contains(bad), "{name}: {bad}");
        }
        assert!(
            !low.contains(" onload=") && !low.contains(" onclick=") && !low.contains(" onmouse")
        );
        assert_eq!(svg.matches("http").count(), 1, "only the namespace");
        assert!(svg.contains("xmlns=\"http://www.w3.org/2000/svg\""));
        for part in svg.split("font-size=\"").skip(1) {
            let size: f64 = part.split('"').next().unwrap().parse().unwrap();
            assert!(size >= 12.0, "{name}: font {size}");
        }
        assert!(svg.contains("illustration, not to scale"));
        let reference = format!("](../images/{name})");
        assert!(page.contains(&reference), "{name} not referenced");
        let alt = page
            .split(&reference)
            .next()
            .unwrap()
            .rsplit("![")
            .next()
            .unwrap();
        assert!(alt.len() > 20, "alt text of {name}");
    }
}

#[test]
fn worked_example_matches_the_code() {
    let r = 8.314_462_618_f64;
    let fluid = Fluid {
        t_red: 300.0,
        rho_red: 1000.0,
        r,
        molar_mass: 0.03,
        t_crit: 300.0,
        p_crit: 5.0e6,
        rho_crit: 1000.0,
        rho_max: 5000.0,
        ideal: Ideal {
            a1: 0.0,
            a2: 0.0,
            c: 2.5,
            power: &[],
            planck: &[],
        },
        residual: Residual {
            power: &[],
            gauss: &[],
            nonanalytic: &[],
        },
    };
    let s = state(&fluid, 300.0, 1000.0).unwrap();
    assert!((s.p - 2_494_338.785_4).abs() < 1e-3, "{}", s.p);
    assert!((s.z - 1.0).abs() < 1e-12);
    let page = read("docs/pages/functions.md");
    assert!(page.contains("2 494 338.7854 Pa") && page.contains("8.314462618 J/(mol K)"));
}

#[test]
fn glossary_terms_have_hover_text_at_first_use() {
    let page = read("docs/pages/functions.md");
    let top = head(&page);
    let before = top.split("## Words to know").next().unwrap();
    for term in ["model", "ideal gas", "density", "pressure", "flash"] {
        assert!(before.contains(&format!(">{term}</abbr>")), "{term}");
    }
}
