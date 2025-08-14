FROM rust:1.74 AS builder
WORKDIR /usr/src/Dockerfile_Generator
COPY . .
RUN cargo build --release
        
FROM debian:bookworm-slim
WORKDIR /app
COPY --from=builder /usr/src/Dockerfile_Generator/target/release/Dockerfile_Generator /app/Dockerfile_Generator
CMD ["./Dockerfile_Generator"]
