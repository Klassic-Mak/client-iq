FROM rust:1.79 AS build
WORKDIR /app
COPY . .
RUN cargo build --release --bin normalization

FROM debian:bookworm-slim
COPY --from=build /app/target/release/normalization /bin/normalization
ENTRYPOINT ["/bin/normalization"]



