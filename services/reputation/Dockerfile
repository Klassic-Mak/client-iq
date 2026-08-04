FROM rust:1.79 AS build
WORKDIR /app
COPY . .
RUN cargo build --release --bin reputation

FROM debian:bookworm-slim
COPY --from=build /app/target/release/reputation /bin/reputation
ENTRYPOINT ["/bin/reputation"]
