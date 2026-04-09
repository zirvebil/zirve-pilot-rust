FROM rust:alpine AS builder

RUN apk add --no-cache musl-dev openssl-dev openssl-libs-static pkgconfig

WORKDIR /usr/src/app

COPY zirve-sdk/rust ./zirve-sdk/rust
COPY zirve-pilot-rust ./zirve-pilot-rust

WORKDIR /usr/src/app/zirve-pilot-rust
RUN cargo build --release

FROM alpine:3.20
RUN apk add --no-cache ca-certificates
WORKDIR /root/
COPY --from=builder /usr/src/app/zirve-pilot-rust/target/release/zirve-pilot-rust .

EXPOSE 8080
CMD ["./zirve-pilot-rust"]
