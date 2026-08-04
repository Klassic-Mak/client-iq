FROM golang:1.22 AS build
WORKDIR /app
COPY . .
RUN go build -o /bin/rules-engine .

FROM gcr.io/distroless/base
COPY --from=build /bin/rules-engine /bin/rules-engine
ENTRYPOINT ["/bin/rules-engine"]
