# Stage 1: bridgething-Quellcode holen und den ha-agent (liegt in ./agent) mitbauen
FROM rust:1-bookworm AS build
ARG BRIDGETHING_REF=db5006f313135f97902ed53f7987878df7979c4f
RUN apt-get update && apt-get install -y --no-install-recommends git pkg-config libssl-dev cmake clang \
 && rm -rf /var/lib/apt/lists/*
WORKDIR /src
RUN git clone --filter=blob:none https://github.com/JoeyEamigh/bridgething.git . && git checkout "$BRIDGETHING_REF"
COPY agent /src/crates/ha-agent
RUN cargo build --release --locked -p bridgething-ha-agent 2>&1 || cargo build --release -p bridgething-ha-agent

# Stage 2: schlankes Runtime-Image
FROM debian:bookworm-slim
RUN apt-get update && apt-get install -y --no-install-recommends bash curl jq unzip ca-certificates \
 && rm -rf /var/lib/apt/lists/*
COPY --from=build /src/target/release/ha-agent /usr/local/bin/ha-agent
COPY run.sh /run.sh
RUN chmod +x /run.sh
CMD ["/run.sh"]
