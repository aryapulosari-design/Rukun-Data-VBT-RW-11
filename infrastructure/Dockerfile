FROM rust:1.100.1-bookworm AS build
WORKDIR /build
COPY backend/Cargo.toml backend/Cargo.lock ./
COPY backend/src ./src
COPY backend/migration ./migration
RUN cargo build --release --locked
FROM debian:bookworm-slim
COPY --from=build /build/target/release/rukundata /usr/local/bin/rukundata
RUN apt-get update && apt-get install -y --no-install-recommends curl && mkdir /mail && chown 65532:65532 /mail
ENV RD_CONTAINER=1
USER 65532:65532
ENTRYPOINT ["rukundata"]
CMD ["serve"]
