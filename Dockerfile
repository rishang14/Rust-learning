FROM rust:latest AS dev
WORKDIR /app

RUN cargo install --locked cargo-watch

COPY Cargo.toml ./
COPY src ./src
RUN cargo build

CMD ["bash"]
