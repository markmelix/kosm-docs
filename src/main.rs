use dioxus::prelude::*;

const REPOSITORY: &str = "https://github.com/markmelix/kosm";

fn main() {
    dioxus::launch(App);
}

#[component]
fn App() -> Element {
    rsx! {
        main { class: "landing",
            header { class: "intro",
                h1 { a { class: "brand", href: REPOSITORY, "kosm" } }
            }
            picture {
                source { "media": "(prefers-reduced-motion: reduce)", "srcset": "deploy-poster.png" }
                img {
                    class: "demo",
                    src: "deploy.gif",
                    width: "760",
                    height: "570",
                    alt: "Deployment demo: ls shows Dockerfile and kosm.toml. bat displays the manifest. kosm deploy builds the app remotely and gives its URL. curl returns Hello world.",
                }
            }
        }
    }
}
