FROM golang:1.22 AS build
WORKDIR /app
COPY . .
RUN go build -o /bin/dashboard-api .

FROM gcr.io/distroless/base
COPY --from=build /bin/dashboard-api /bin/dashboard-api
ENTRYPOINT ["/bin/dashboard-api"]
