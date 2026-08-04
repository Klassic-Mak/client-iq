FROM rust:1.79 AS build
WORKDIR /app
COPY . .
RUN cargo build --release --bin risk-scoring

FROM debian:bookworm-slim
COPY --from=build /app/target/release/risk-scoring /bin/risk-scoring
ENTRYPOINT ["/bin/risk-scoring"]
