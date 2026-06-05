FROM rust:1.95-alpine AS builder

WORKDIR /app
COPY . .

RUN --mount=type=cache,target=/usr/local/cargo/registry \
    --mount=type=cache,target=/app/target \
    cargo build

RUN --mount=type=cache,target=/app/target \
    cp /app/target/debug/stalwart_api /app/stalwart_api

FROM scratch

COPY --from=builder /etc/ssl/certs/ca-certificates.crt /etc/ssl/certs/
COPY --from=builder /app/stalwart_api /stalwart_api

EXPOSE 8080
ENTRYPOINT ["/stalwart_api"]
