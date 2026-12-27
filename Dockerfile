FROM rust:1.83-alpine AS builder
RUN apk add --no-cache musl-dev
WORKDIR /app
COPY Cargo.toml Cargo.lock ./
COPY src ./src
RUN cargo build --release --locked

FROM alpine:3.21
RUN addgroup -S ferrum && adduser -S ferrum -G ferrum
COPY --from=builder /app/target/release/ferrumlb /usr/local/bin/ferrumlb
USER ferrum
EXPOSE 8080 9090
ENTRYPOINT ["ferrumlb"]
CMD ["start", "--config", "/etc/ferrumlb/ferrumlb.toml"]
