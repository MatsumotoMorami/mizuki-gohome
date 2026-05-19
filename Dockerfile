FROM rust:1-bookworm AS builder

WORKDIR /app
COPY Cargo.toml Cargo.lock ./
COPY src ./src
RUN cargo build --release --locked

FROM debian:bookworm-slim

WORKDIR /app
COPY --from=builder /app/target/release/mizuki-gohome /usr/local/bin/mizuki-gohome

ENV HOST=0.0.0.0
ENV PORT=33399
EXPOSE 33399

CMD ["mizuki-gohome"]
