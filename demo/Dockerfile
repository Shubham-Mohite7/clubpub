# syntax=docker/dockerfile:1
# Demo image: the ClubPub backend (repository root) plus the demo seed
# program (demo/seed, uses ClubPub as a library), built in one pass.
# Build context is the repository root (see demo/docker-compose.yml).

FROM rust:1-alpine AS build
RUN apk add --no-cache musl-dev gcc
WORKDIR /src
COPY . .
ENV CARGO_TARGET_DIR=/target
RUN --mount=type=cache,target=/usr/local/cargo/registry \
    --mount=type=cache,target=/target \
    cargo build --release --locked \
    && cp Cargo.lock demo/seed/Cargo.lock \
    && cargo build --release --manifest-path demo/seed/Cargo.toml \
    && mkdir /out \
    && cp /target/release/clubpub /target/release/clubpub-seed /out/

FROM scratch
COPY --from=build /etc/ssl/certs/ca-certificates.crt /etc/ssl/certs/ca-certificates.crt
COPY --from=build /out/ /
USER 65534:65534
EXPOSE 8080
ENTRYPOINT ["/clubpub"]
CMD ["/config.toml"]
