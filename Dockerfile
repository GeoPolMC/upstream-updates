FROM rust:alpine AS build
RUN apk add --no-cache musl-dev build-base
WORKDIR /build
COPY Cargo.toml Cargo.lock ./
COPY src ./src
RUN cargo build --locked --release
FROM scratch
WORKDIR /app
COPY --from=build /build/target/release/upstream-updates /upstream-updates
ENTRYPOINT ["/upstream-updates"]
