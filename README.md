## Kosm docs

The Kosm landing page is a static Dioxus Web app with a terminal demo recorded using [VHS](https://github.com/charmbracelet/vhs).

### Run locally

Install Rust, the WebAssembly target, and [Trunk](https://trunkrs.dev/).

```sh
rustup target add wasm32-unknown-unknown
trunk serve
```

Open `http://127.0.0.1:8080`. Run `trunk build --release --public-url ./`
to generate a static site in `dist/`.

### Record the demo

Install VHS, ttyd, FFmpeg, JetBrains Mono, bat, and curl. From the repository
root, run:

```sh
vhs demo/deploy.tape
```

The tape replays the deploy output and makes a read-only request to the
public Hello World service. It writes the video and poster to `assets/`.

### Deploy to Socrat

From the repository root, run:

```sh
kosm login
kosm deploy
```

The service URL is `https://kosm-docs.apps.socrat.alchemmist.xyz`.

### License

[Apache License 2.0](LICENSE).
