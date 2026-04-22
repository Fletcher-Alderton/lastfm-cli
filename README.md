# lastfm-cli

A command-line interface for the entire [Last.fm API](https://www.last.fm/api), built in Rust.

## Features

- **Full API coverage** — every Last.fm API method accessible from your terminal
- **Browser-based login** — spins up a local server and catches the OAuth callback automatically
- **Mobile login** — authenticate with username and password for headless environments
- **Persistent sessions** — log in once, stay authenticated indefinitely
- **Simple configuration** — credentials stored in a single JSON file

## Installation

### From crates.io

```sh
cargo install lastfm-cli
```

### From source

```sh
git clone https://github.com/Fletcher-Alderton/lastfm-cli.git
cd lastfm-cli
cargo install --path .
```

## Quick Start

1. **Get a Last.fm API account** — create one at [last.fm/api/account/create](https://www.last.fm/api/account/create)

2. **Save your credentials**

   ```sh
   lastfm-cli config --api-key YOUR_API_KEY --api-secret YOUR_API_SECRET
   ```

3. **Log in**

   ```sh
   lastfm-cli login
   ```

   A browser window will open. Authorize the app and you're done.

4. **Start using it**

   ```sh
   lastfm-cli user get-info --user yourname
   ```

## Usage

### Searching

```sh
# Find an artist
lastfm-cli artist search --artist "Radiohead"

# Find a track
lastfm-cli track search --track "Karma Police"

# Find an album
lastfm-cli album search --album "OK Computer"
```

### Scrobbling

```sh
# Scrobble a track
lastfm-cli track scrobble --artist "Radiohead" --track "Karma Police" --timestamp 1700000000

# Update now playing
lastfm-cli track update-now-playing --artist "Radiohead" --track "Karma Police"
```

### User Stats

```sh
# Get your profile info
lastfm-cli user get-info --user fletcher

# Recent listening history
lastfm-cli user get-recent-tracks --user fletcher

# Top artists for a time period
lastfm-cli user get-top-artists --user fletcher --period 6month

# Top albums
lastfm-cli user get-top-albums --user fletcher --period overall

# Loved tracks
lastfm-cli user get-loved-tracks --user fletcher
```

### Charts

```sh
# Global top artists
lastfm-cli chart get-top-artists

# Global top tracks
lastfm-cli chart get-top-tracks

# Top artists in a country
lastfm-cli geo get-top-artists --country "United States"
```

### Track Interactions

```sh
# Love a track
lastfm-cli track love --artist "Radiohead" --track "Karma Police"

# Unlove a track
lastfm-cli track unlove --artist "Radiohead" --track "Karma Police"

# Get track info
lastfm-cli track get-info --artist "Radiohead" --track "Karma Police"
```

### Tagging

```sh
# Tag an artist
lastfm-cli artist add-tags --artist "Radiohead" --tags "alternative,electronic"

# Tag a track
lastfm-cli track add-tags --artist "Radiohead" --track "Idioteque" --tags "electronic"

# Get top tags for an album
lastfm-cli album get-top-tags --artist "Radiohead" --album "Kid A"
```

### Discovery

```sh
# Find similar artists
lastfm-cli artist get-similar --artist "Radiohead"

# Find similar tracks
lastfm-cli track get-similar --artist "Radiohead" --track "Everything In Its Right Place"

# Explore a tag
lastfm-cli tag get-top-artists --tag "shoegaze"
lastfm-cli tag get-top-tracks --tag "post-punk"
```

## Commands

| Group | Subcommands |
|---|---|
| `album` | `add-tags`, `get-info`, `get-tags`, `get-top-tags`, `remove-tag`, `search` |
| `artist` | `add-tags`, `get-correction`, `get-info`, `get-similar`, `get-tags`, `get-top-albums`, `get-top-tags`, `get-top-tracks`, `remove-tag`, `search` |
| `chart` | `get-top-artists`, `get-top-tags`, `get-top-tracks` |
| `geo` | `get-top-artists`, `get-top-tracks` |
| `library` | `get-artists` |
| `tag` | `get-info`, `get-similar`, `get-top-albums`, `get-top-artists`, `get-top-tags`, `get-top-tracks`, `get-weekly-chart-list` |
| `track` | `add-tags`, `get-correction`, `get-info`, `get-similar`, `get-tags`, `get-top-tags`, `love`, `remove-tag`, `scrobble`, `search`, `unlove`, `update-now-playing` |
| `user` | `get-friends`, `get-info`, `get-loved-tracks`, `get-personal-tags`, `get-recent-tracks`, `get-top-albums`, `get-top-artists`, `get-top-tags`, `get-top-tracks`, `get-weekly-album-chart`, `get-weekly-artist-chart`, `get-weekly-chart-list`, `get-weekly-track-chart` |

Run `lastfm-cli <group> --help` for details on any command group, or `lastfm-cli <group> <subcommand> --help` for a specific subcommand.

## Authentication

lastfm-cli supports two authentication flows. Both produce a session key that persists indefinitely — you only need to log in once.

### Browser-based (recommended)

```sh
lastfm-cli login
```

Opens your default browser to Last.fm's authorization page. A local HTTP server starts in the background to catch the callback and complete authentication automatically.

### Mobile / headless

```sh
lastfm-cli login-mobile --username yourname
```

Prompts for your password and authenticates directly against the API. Useful for servers, containers, or environments without a browser.

### Managing sessions

```sh
# Check current auth state
lastfm-cli status

# Log out (clears session key)
lastfm-cli logout
```

## Configuration

Credentials are stored in:

```
~/.config/lastfm-cli/config.json
```

This file contains your API key, API secret, and session key (after login). Set your credentials with:

```sh
lastfm-cli config --api-key YOUR_API_KEY --api-secret YOUR_API_SECRET
```

## Building from Source

Requires [Rust](https://www.rust-lang.org/tools/install) 1.70 or later.

```sh
git clone https://github.com/Fletcher-Alderton/lastfm-cli.git
cd lastfm-cli
cargo build --release
```

The binary will be at `target/release/lastfm-cli`.

## License

[MIT](https://opensource.org/licenses/MIT)
