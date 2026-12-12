# ==========================================
# STAGE 1: Builder (Caches dependencies)
# ==========================================
FROM rust:slim AS builder
WORKDIR /app

# 1. Copy ONLY the Cargo.toml (Removed Cargo.lock so it doesn't fail)
COPY Cargo.toml ./

# 2. Create a dummy main.rs to trick Cargo into compiling ONLY dependencies
RUN mkdir src && echo "fn main() {}" > src/main.rs
RUN cargo build --release

# 3. Copy your actual source code
COPY src ./src

# 4. Touch the main file so Cargo knows to rebuild just YOUR code, not the deps
RUN touch src/main.rs
RUN cargo build --release

# ==========================================
# STAGE 2: Runtime (Tiny image, fast deploy)
# ==========================================
FROM debian:bookworm-slim
WORKDIR /app

# Install SSL certs (needed to talk to Discord API)
RUN apt-get update && apt-get install -y ca-certificates && rm -rf /var/lib/apt/lists/*

# Copy the compiled binary from the builder stage
COPY --from=builder /app/target/release/zynova-embed-bot /app/zynova-embed-bot

# Run the bot
CMD ["./zynova-embed-bot"]
