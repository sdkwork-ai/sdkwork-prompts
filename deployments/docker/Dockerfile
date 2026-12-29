FROM rust:1-bookworm AS builder
WORKDIR /src
COPY . .
RUN cargo build --release -p sdkwork-api-prompts-standalone-gateway

FROM debian:bookworm-slim
RUN apt-get update && apt-get install -y --no-install-recommends ca-certificates && rm -rf /var/lib/apt/lists/*
WORKDIR /app
COPY database /app/database
COPY etc/oem /app/etc/oem
ENV SDKWORK_PROMPTS_APP_ROOT=/app
COPY --from=builder /src/target/release/sdkwork-api-prompts-standalone-gateway /usr/local/bin/sdkwork-api-prompts-standalone-gateway
ENV SDKWORK_PROMPTS_APPLICATION_PUBLIC_INGRESS_BIND=0.0.0.0:8080
EXPOSE 8080
CMD ["sdkwork-api-prompts-standalone-gateway"]
