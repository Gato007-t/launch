# Built from the repository root: docker build -f crates/majestic-telemetry-server/Dockerfile .
FROM rust:1-slim AS build
WORKDIR /src
# The root manifest only for the shared crate's workspace settings (edition, lints).
COPY Cargo.toml Cargo.toml
# Every crate the server's Cargo.lock builds from a path (tests/test_service_images.py checks the list).
COPY crates/majestic-addresses crates/majestic-addresses
COPY crates/majestic-bench crates/majestic-bench
COPY crates/majestic-core crates/majestic-core
COPY crates/majestic-guest-stack crates/majestic-guest-stack
COPY crates/majestic-hooks crates/majestic-hooks
COPY crates/majestic-perf-format crates/majestic-perf-format
COPY crates/majestic-platform crates/majestic-platform
COPY crates/majestic-system crates/majestic-system
COPY crates/majestic-telemetry crates/majestic-telemetry
COPY crates/majestic-telemetry-server crates/majestic-telemetry-server
RUN cargo build --release --locked --manifest-path crates/majestic-telemetry-server/Cargo.toml

FROM debian:stable-slim
COPY --from=build /src/crates/majestic-telemetry-server/target/release/majestic-telemetry-server /usr/local/bin/
# Railway's proxy sets X-Real-IP to the client's address; it is the header the server read first before
# MAJESTIC_TELEMETRY_CLIENT_IP_HEADER existed, so this keeps the same address for the rate limits (README "Hosting").
ENV MAJESTIC_TELEMETRY_DB=/data/telemetry.sqlite3 MAJESTIC_TELEMETRY_TRUST_PROXY=1 \
    MAJESTIC_TELEMETRY_CLIENT_IP_HEADER=x-real-ip
CMD ["majestic-telemetry-server"]
