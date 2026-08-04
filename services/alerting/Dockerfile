FROM golang:1.22 AS build
WORKDIR /app
COPY . .
RUN go build -o /bin/alerting .

FROM gcr.io/distroless/base
COPY --from=build /bin/alerting /bin/alerting
ENTRYPOINT ["/bin/alerting"]
