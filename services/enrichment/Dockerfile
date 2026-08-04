FROM rust:1.79 AS build
WORKDIR /app
COPY . .
RUN cargo build --release --bin enrichment

FROM debian:bookworm-slim
COPY --from=build /app/target/release/enrichment /bin/enrichment
ENTRYPOINT ["/bin/enrichment"]
