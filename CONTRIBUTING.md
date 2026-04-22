# Contributing to lastfm-cli

Thanks for your interest in contributing! Here's how to get started.

## Setup

1. Fork and clone the repo:
   ```sh
   git clone https://github.com/<your-username>/lastfm-cli.git
   cd lastfm-cli
   ```
2. Build the project:
   ```sh
   cargo build
   ```

## Running Locally

```sh
cargo run -- --help
```

To test commands that hit the Last.fm API, you'll need a [Last.fm API account](https://www.last.fm/api/account/create). Set your API key and shared secret before running:

```sh
export LASTFM_API_KEY="your_api_key"
export LASTFM_SHARED_SECRET="your_shared_secret"
```

## Code Style

- Follow existing patterns in the codebase.
- Format your code with `cargo fmt`.
- Ensure there are no warnings from `cargo clippy`.

## Pull Requests

- Describe what your PR does and why.
- Keep the scope focused — one feature or fix per PR.
- Make sure the project builds and passes `cargo clippy` before submitting.

## Issues

Found a bug or have a feature idea? [Open an issue](https://github.com/Fletcher-Alderton/lastfm-cli/issues) — we'd love to hear from you.
