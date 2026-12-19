# majestic-server in a container (docs/server.md, section 3). Build context: the repository root:
#   docker build -f packaging/server/Dockerfile -t majestic-server .
#
# The image holds none of Minecraft's files. Prepare them on the host from your own Minecraft 26.3
# (majestic-prepare --prepare, see packaging/PLAY.txt) and mount the folder it writes, read-only:
#   docker run -d --name majestic -p 25565:25565 --stop-timeout 180 \
#     -v majestic-data:/data \
#     -v /path/to/.local/majestic-client/26.3:/opt/majestic/.local/majestic-client/26.3:ro \
#     -e MAJESTIC_EULA=true -e MAJESTIC_WHITELIST=true -e MAJESTIC_PLAYERS=Alex,Steve -e MAJESTIC_OP=Alex \
#     majestic-server
#
# MAJESTIC_EULA=true accepts the Minecraft EULA (https://aka.ms/MinecraftEULA) for this server. The first
# start writes /data/server.toml from MAJESTIC_* (EULA, WORLD, SEED, PORT, WHITELIST, PLAYERS, OP); later
# starts use the file. Manage it with `docker exec majestic majestic-server status|cmd|backup|logs ...`.
FROM rust:1-slim-bookworm AS build
WORKDIR /src
COPY . .
# The server build of the game (no sound, no controllers: it needs neither ALSA nor udev) as majestic-engine.
RUN cargo build --release --locked -p majestic-game --no-default-features --bin majestic-client \
    && cargo build --release --locked -p majestic-server --bin majestic-server \
    && mkdir /out && cp target/release/majestic-client /out/majestic-engine && cp target/release/majestic-server /out/

FROM debian:bookworm-slim
RUN useradd --system --home-dir /data --shell /usr/sbin/nologin majestic \
    && mkdir -p /data /opt/majestic/.local/majestic-client \
    && chown majestic:majestic /data
COPY --from=build /out/ /opt/majestic/
ENV PATH=/opt/majestic:$PATH \
    MAJESTIC_NO_AUDIO=1
WORKDIR /data
VOLUME /data
EXPOSE 25565
USER majestic
# SIGTERM makes majestic-server stop the game cleanly (it saves first): give it --stop-timeout 180.
CMD ["sh", "-c", "test -f server.toml || majestic-server init --yes || exit 1; exec majestic-server run"]
