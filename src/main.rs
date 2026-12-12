use dioxus::prelude::*;

const REPOSITORY: &str = "https://github.com/markmelix/kosm";
const SOCRAT: &str = "https://github.com/alchemmist/homelab";

fn main() {
    dioxus::launch(App);
}

#[component]
fn App() -> Element {
    rsx! {
        OrbitField {}
        main { class: "landing",
            header { class: "intro",
                h1 {
                    a { class: "brand", href: REPOSITORY,
                        span { class: "brand-mark", aria_hidden: "true", "⊹" }
                        "kosm"
                    }
                }
                p { class: "tagline",
                    "A PaaS for effortless service deployment on the "
                    a { href: SOCRAT, "Socrat cluster" }
                    "."
                }
            }
            ManifestExample {}
        }
    }
}

#[component]
fn ManifestExample() -> Element {
    rsx! {
        figure { class: "manifest",
            figcaption { "kosm.toml" }
            pre {
                code {
                    span { class: "key", "version" }
                    " = "
                    span { class: "number", "1" }
                    "\n\n"
                    span { class: "section", "[service]" }
                    "\n"
                    span { class: "key", "name" }
                    " = "
                    span { class: "string", "\"hello\"" }
                    "\n"
                    span { class: "key", "port" }
                    " = "
                    span { class: "number", "8080" }
                }
            }
        }
    }
}

#[component]
fn OrbitField() -> Element {
    let (stars, orbits) = draw_field();

    rsx! {
        div { class: "orbit-field", aria_hidden: "true",
            pre { class: "star-map", "{stars}" }
            pre { class: "orbit-map", "{orbits}" }
        }
    }
}

fn draw_field() -> (String, String) {
    const WIDTH: usize = 148;
    const HEIGHT: usize = 72;
    const TRACKS: [(f64, f64, f64, f64, f64); 3] = [
        (-0.23, 0.06, 0.91, 0.35, -0.53),
        (0.25, -0.08, 0.99, 0.58, 0.48),
        (0.57, 0.25, 0.48, 0.24, -0.55),
    ];

    let mut stars = String::new();
    let mut orbits = String::new();

    for row in 0..HEIGHT {
        for column in 0..WIDTH {
            let hash = (row as u32 * 0x9e37 + column as u32).wrapping_mul(0x85eb_ca6b);
            stars.push(match (hash ^ (hash >> 13)) % 113 {
                0 => '+',
                1..=4 => '.',
                _ => ' ',
            });

            let x = column as f64 / (WIDTH - 1) as f64 * 2.0 - 1.0;
            let y = row as f64 / (HEIGHT - 1) as f64 * 2.0 - 1.0;
            let mut glyph = ' ';

            for (index, &(center_x, center_y, major, minor, angle)) in TRACKS.iter().enumerate() {
                let (sin, cos) = angle.sin_cos();
                let dx = x - center_x;
                let dy = y - center_y;
                let u = (dx * cos + dy * sin) / major;
                let v = (-dx * sin + dy * cos) / minor;
                let distance = u.hypot(v);

                if (distance - 1.0).abs() < 0.027 {
                    glyph = match (row + column * 3 + index) % 12 {
                        0 => '+',
                        1..=3 => ':',
                        4..=8 => '.',
                        _ => glyph,
                    };
                }
            }

            orbits.push(glyph);
        }

        stars.push('\n');
        orbits.push('\n');
    }

    (stars, orbits)
}
