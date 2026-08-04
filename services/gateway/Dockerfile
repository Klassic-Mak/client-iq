FROM golang:1.22 AS build
WORKDIR /app
COPY . .
RUN go build -o /bin/gateway .

FROM gcr.io/distroless/base
COPY --from=build /bin/gateway /bin/gateway
ENTRYPOINT ["/bin/gateway"]
