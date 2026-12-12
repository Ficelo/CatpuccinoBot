FROM rust:latest

WORKDIR /usr/src/rust-api
COPY . .

ENV SQLX_OFFLINE=true
RUN cargo install --path .

CMD ["rust-api"]
