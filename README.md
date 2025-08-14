# Rust Microservices Project

This project contains three microservices built with Rust, Axum, and connections to DynamoDB and PostgreSQL.

## Getting Started

### Prerequisites

*   [Rust](https://www.rust-lang.org/tools/install)
*   [Docker](https://www.docker.com/get-started) (for running databases)

### Installation

1.  Clone the repository:
    ```bash
    git clone <repository_url>
    cd rust-up
    ```

2.  Create a `.env` file in the root of the project and add the following environment variables:
    ```
    DATABASE_URL="postgresql://user:password@host:port/database"
    AWS_ACCESS_KEY_ID="your_aws_access_key_id"
    AWS_SECRET_ACCESS_KEY="your_aws_secret_access_key"
    AWS_REGION="your_aws_region"
    ```

## Usage

### Running the Services

To run each service, use the following commands:

*   **Service 1:**
    ```bash
    cargo run -p service1
    ```

*   **Service 2:**
    ```bash
    cargo run -p service2
    ```

*   **Service 3:**
    ```bash
    cargo run -p service3
    ```

### Running the Tests

To run all tests, use the following command:

```bash
cargo test
```

To run tests for a specific service, use the `-p` flag:

```bash
cargo test -p service1
```

### Formatting and Linting

*   **Format the code:**
    ```bash
    cargo fmt
    ```

*   **Lint the code:**
    ```bash
    cargo clippy
    ```

## Project Structure

The project is a Cargo workspace with three microservices:

*   `service1`: A simple microservice.
*   `service2`: A simple microservice.
*   `service3`: A simple microservice.

Each service has its own `Cargo.toml` and `src/main.rs` file.
