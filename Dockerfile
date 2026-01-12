FROM rust:1.92

WORKDIR /app

# Install cargo-watch for hot development reloading
RUN cargo install cargo-watch

# Initialize a dummy project to cache dependencies
# This is a common pattern to speed up rebuilds when only source code changes
COPY Cargo.toml Cargo.lock ./
RUN mkdir src && echo "fn main() {}" > src/main.rs
RUN cargo build
RUN rm -rf src

# Copy the actual source code
COPY . .

# The command will be overridden by docker-compose for dev
CMD ["cargo", "run"]
