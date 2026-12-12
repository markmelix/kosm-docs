use dioxus::prelude::*;

const REPOSITORY: &str = "https://github.com/markmelix/kosm";
const RELEASES: &str = "https://github.com/markmelix/kosm/releases/latest";
const PILOT_SPEC: &str =
    "https://github.com/markmelix/kosm/blob/main/specs/09-12-2026-socrat-pilot.md";
const EXAMPLE_REPOSITORY: &str = "https://github.com/markmelix/test-app";

const MANIFEST: &str = "version = 1\n\n[service]\nname = \"hello\"\nport = 8080";
const DEPLOY: &str = "kosm login\nkosm validate\nkosm deploy";
const OPERATE: &str = "kosm status\nkosm logs\nkosm rollback";

fn main() {
    dioxus::launch(App);
}

#[component]
fn App() -> Element {
    rsx! {
        a { class: "skip", href: "#main-content", "Skip to content" }
        header { class: "site-header shell",
            a { class: "wordmark", href: "#top", "kosm" }
            nav { aria_label: "Main navigation",
                a { href: "#quick-start", "Quick start" }
                a { href: "#how-it-works", "How it works" }
                a { class: "nav-source", href: REPOSITORY, "GitHub" }
            }
        }
        main { id: "main-content",
            section { class: "hero shell", id: "top", aria_labelledby: "hero-title",
                div { class: "hero-copy",
                    p { class: "eyebrow", "Open-source PaaS for Socrat" }
                    h1 { id: "hero-title", "From Dockerfile to " em { "live service." } }
                    p { class: "lede",
                        "Deploy an HTTP app from your terminal. Kosm builds the image remotely and serves your app over HTTPS on Socrat."
                    }
                    div { class: "actions",
                        a { class: "button primary", href: "#quick-start", "Deploy your first app" }
                        a { class: "button secondary", href: RELEASES, "Download CLI" }
                    }
                }
                figure { class: "hero-art",
                    img { src: "header.webp", width: "2172", height: "724", alt: "The Kosm wordmark beside a ringed purple planet" }
                }
            }
            QuickStart {}
            section { class: "architecture shell", id: "how-it-works",
                p { class: "eyebrow", "Architecture" }
                h2 { "What happens on deploy" }
                ol { class: "flow",
                    li {
                        h3 { "Authenticate" }
                        p { "Sign in with your approved Socrat account through Authentik. The CLI sends your deploy request to the Kosm API." }
                    }
                    li {
                        h3 { "Build remotely" }
                        p { "Kosm sends your Docker build to BuildKit and stores the resulting image in Harbor." }
                    }
                    li {
                        h3 { "Serve over HTTPS" }
                        p { "The controller rolls out your container on Kubernetes and routes its service hostname through Socrat’s shared HTTPS entry point." }
                    }
                }
                a { class: "text-link", href: PILOT_SPEC, "Read the Socrat pilot spec" }
            }
        }
        footer { class: "site-footer shell",
            a { class: "wordmark", href: "#top", "kosm" }
            span { "Apache-2.0" }
            a { href: REPOSITORY, "Source on GitHub" }
        }
    }
}

#[component]
fn QuickStart() -> Element {
    rsx! {
        section { class: "quick-start", id: "quick-start",
            div { class: "shell quick-grid",
                div {
                    p { class: "eyebrow", "Quick start" }
                    h2 { "Deploy an HTTP service" }
                    ol { class: "instructions",
                        li {
                            a { href: RELEASES, "Download the CLI" }
                            " for your OS and put "
                            code { "kosm" }
                            " on your PATH."
                        }
                        li {
                            "Add "
                            code { "kosm.toml" }
                            " next to your Dockerfile. Run as a non-root user, listen on all interfaces at the declared port, and return a successful HTTP response at "
                            code { "/" }
                            "."
                        }
                        li { "Sign in with an approved Socrat account, then validate and deploy." }
                    }
                    a { class: "text-link", href: EXAMPLE_REPOSITORY, "Browse the example app" }
                }
                div { class: "examples",
                    CodeExample {}
                    p { class: "example-url",
                        "Example URL "
                        code { "hello.apps.socrat.alchemmist.xyz" }
                    }
                }
            }
        }
    }
}

#[component]
fn CodeExample() -> Element {
    let mut selected = use_signal(|| 0);
    let examples = [
        ("kosm.toml", MANIFEST),
        ("Deploy", DEPLOY),
        ("Operate", OPERATE),
    ];
    let current = selected();

    rsx! {
        div { class: "code-window",
            div { class: "example-controls", role: "group", aria_label: "Code examples",
                for (index, (label, _)) in examples.iter().enumerate() {
                    button {
                        key: "{label}",
                        r#type: "button",
                        aria_pressed: if current == index { "true" } else { "false" },
                        onclick: move |_| selected.set(index),
                        "{label}"
                    }
                }
            }
            pre { id: "example-code", tabindex: "0", aria_live: "polite",
                code { "{examples[current].1}" }
            }
        }
    }
}
