FROM rust:1.100-bookworm AS build

RUN rustup target add wasm32-unknown-unknown

RUN archive="trunk-$(uname -m)-unknown-linux-gnu.tar.gz" \
    && release="https://github.com/trunk-rs/trunk/releases/download/v0.22.1" \
    && curl -fsSL "$release/$archive" -o "/tmp/$archive" \
    && curl -fsSL "$release/$archive.sha256" -o "/tmp/$archive.sha256" \
    && printf '%s  %s\n' "$(cat "/tmp/$archive.sha256")" "/tmp/$archive" | sha256sum -c - \
    && tar -xzf "/tmp/$archive" -C /usr/local/bin trunk

WORKDIR /app
COPY Cargo.toml Cargo.lock index.html ./
COPY src/ src/
COPY assets/ assets/
RUN trunk build --release --locked --public-url ./

FROM nginxinc/nginx-unprivileged:stable-alpine

COPY --from=build /app/dist/ /usr/share/nginx/html/
USER 101:101
EXPOSE 8080
