FROM rust:1.79 AS build
WORKDIR /app
COPY . .
RUN cargo build --release --bin bot-detection

FROM debian:bookworm-slim
COPY --from=build /app/target/release/bot-detection /bin/bot-detection
ENTRYPOINT ["/bin/bot-detection"]
