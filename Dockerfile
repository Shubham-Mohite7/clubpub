# syntax=docker/dockerfile:1
# ClubPub – Multi-Stage-Build, Ergebnis: eine statische musl-Binary (Spec §2.2, §5.7)

# --- Build -------------------------------------------------------------------
FROM rust:1-alpine AS build
# musl-dev/gcc: für gebündeltes SQLite (libsqlite3-sys) und ring (rustls)
RUN apk add --no-cache musl-dev gcc
WORKDIR /src

# Abhängigkeiten zuerst bauen (Layer-Cache)
COPY Cargo.toml Cargo.lock ./
RUN mkdir src && echo 'fn main() {}' > src/main.rs && echo '' > src/lib.rs \
    && cargo build --release --locked \
    && rm -rf src

COPY . .
RUN touch src/main.rs src/lib.rs \
    && cargo build --release --locked \
    && strip target/release/clubpub

# --- Laufzeit ----------------------------------------------------------------
FROM scratch
# CA-Zertifikate für ausgehende HTTPS-Zustellungen
COPY --from=build /etc/ssl/certs/ca-certificates.crt /etc/ssl/certs/ca-certificates.crt
COPY --from=build /src/target/release/clubpub /clubpub
USER 65534:65534
EXPOSE 8080
VOLUME ["/data"]
ENTRYPOINT ["/clubpub"]
CMD ["/config.toml"]
