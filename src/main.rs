use dioxus::prelude::*;

const REPOSITORY: &str = "https://github.com/markmelix/kosm";
const SOCRAT: &str = "https://github.com/alchemmist/homelab";

fn main() {
    dioxus::launch(App);
}

#[component]
fn App() -> Element {
    rsx! {
        main { class: "landing",
            header { class: "intro",
                h1 {
                    a { class: "brand", href: REPOSITORY,
                        span { class: "planet", aria_hidden: "true",
                            span { class: "planet-core" }
                        }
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
