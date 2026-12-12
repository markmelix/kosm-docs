## Kosm docs

The Kosm landing page is a static Dioxus Web app. The example manifest follows the [Kosm README](https://github.com/markmelix/kosm).
The CSS planet mark takes its cue from the original Kosm header.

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
