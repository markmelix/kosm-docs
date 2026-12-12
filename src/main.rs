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
                h1 { a { class: "brand", href: REPOSITORY, "kosm" } }
                p { class: "tagline",
                    "A PaaS for effortless service deployment on the "
                    a { href: SOCRAT, "Socrat cluster" }
                    "."
                }
            }
            video {
                class: "demo",
                aria_label: "Deployment demo: list Dockerfile and kosm.toml, view the manifest with bat, run kosm deploy, and curl the service to see Hello world.",
                playsinline: true,
                r#loop: true,
                controls: true,
                poster: "deploy-poster.png",
                src: "deploy.mp4",
                onmounted: |_| {
                    document::eval(
                        r#"const video = document.querySelector(".demo");
                        video.muted = true;
                        if (!matchMedia("(prefers-reduced-motion: reduce)").matches) {
                            await video.play().catch(() => {});
                        }"#,
                    );
                },
            }
        }
    }
}
