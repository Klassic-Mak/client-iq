FROM golang:1.22 AS build
WORKDIR /app
COPY . .
RUN go build -o /bin/ingestion .

FROM gcr.io/distroless/base
COPY --from=build /bin/ingestion /bin/ingestion
ENTRYPOINT ["/bin/ingestion"]
