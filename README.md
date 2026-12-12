## Kosm docs

The Kosm landing page is a static Dioxus Web app. The example manifest follows the [Kosm README](https://github.com/markmelix/kosm).
The ASCII background is drawn in Rust from three overlapping orbital tracks.

### Run locally

Install Rust, the WebAssembly target, and [Trunk](https://trunkrs.dev/).

```sh
rustup target add wasm32-unknown-unknown
trunk serve
```

Open `http://127.0.0.1:8080`. Run `trunk build --release --public-url ./`
to generate a static site in `dist/`.

### Deploy to Socrat

From the repository root, run:

```sh
kosm login
kosm deploy
```

The service URL is `https://kosm-docs.apps.socrat.alchemmist.xyz`.

### License

[Apache License 2.0](LICENSE).
