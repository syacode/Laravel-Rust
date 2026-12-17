# ---------- Stage 1: Build ----------
FROM rust:1.82-alpine AS builder

RUN apk add --no-cache musl-dev pkgconfig openssl-dev

WORKDIR /app

# Copy Cargo files dulu supaya cache laju
# Kalau code tak ubah, dia tak build balik dependency
COPY Cargo.toml Cargo.lock ./
# Buat dummy main supaya dependency download dulu
RUN mkdir src && echo "fn main() {}" > src/main.rs
RUN cargo build --release
RUN rm -rf src

# Copy code sebenar
COPY src ./src

# Build betul-betul
RUN touch src/main.rs && cargo build --release

# ---------- Stage 2: Runtime - Kecik je ----------
FROM alpine:3.20

RUN apk add --no-cache ca-certificates libgcc

WORKDIR /app

# Copy binary dari builder
COPY --from=builder /app/target/release/rust-app /app/rust-app

# Kalau app awak nama lain, tukar sini:
# Contoh kalau dalam Cargo.toml [[bin]] name = "api"
# Jadi: COPY --from=builder /app/target/release/api /app/api

EXPOSE 8000

CMD ["./rust-app"]