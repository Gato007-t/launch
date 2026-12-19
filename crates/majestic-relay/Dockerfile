# The Play with friends relay, for anyone to run (docs/play-with-friends.md, "Running your own relay").
# Build context: the repository root (the workspace's manifests and lockfile):
#   docker build -f crates/majestic-relay/Dockerfile -t majestic-relay .
FROM rust:1-slim-bookworm AS build
WORKDIR /src
COPY . .
RUN cargo build --release --locked -p majestic-relay \
    && cp target/release/majestic-relay /majestic-relay

FROM debian:bookworm-slim
COPY --from=build /majestic-relay /usr/local/bin/majestic-relay
ENV PORT=7000
EXPOSE 7000
USER nobody
CMD ["majestic-relay"]
