## Kosm docs

The Kosm landing page is a static Dioxus Web app. Its examples and architecture
overview follow the [Kosm README](https://github.com/markmelix/kosm) and
[Socrat pilot spec](https://github.com/markmelix/kosm/blob/main/specs/09-12-2026-socrat-pilot.md).
The header artwork comes from the Kosm repository.

### Run locally

Install Rust, the WebAssembly target, and [Trunk](https://trunkrs.dev/).

```sh
rustup target add wasm32-unknown-unknown
trunk serve
```

Open `http://127.0.0.1:8080`. Run `trunk build --release --public-url ./`
to generate a static site in `dist/`.

### License

[Apache License 2.0](LICENSE).
