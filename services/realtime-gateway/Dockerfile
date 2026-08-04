FROM golang:1.22 AS build
WORKDIR /app
COPY . .
RUN go build -o /bin/realtime-gateway .

FROM gcr.io/distroless/base
COPY --from=build /bin/realtime-gateway /bin/realtime-gateway
ENTRYPOINT ["/bin/realtime-gateway"]
