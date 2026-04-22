use clap::Subcommand;

#[derive(Subcommand)]
pub enum TrackCommands {
    /// Get info about a track
    GetInfo {
        #[arg(long)]
        artist: String,
        #[arg(long)]
        track: String,
        #[arg(long)]
        mbid: Option<String>,
        #[arg(long)]
        username: Option<String>,
        #[arg(long)]
        autocorrect: Option<u8>,
    },
    /// Get a correction for a track name
    GetCorrection {
        #[arg(long)]
        artist: String,
        #[arg(long)]
        track: String,
    },
    /// Get similar tracks
    GetSimilar {
        #[arg(long)]
        artist: String,
        #[arg(long)]
        track: String,
        #[arg(long)]
        mbid: Option<String>,
        #[arg(long)]
        limit: Option<u32>,
        #[arg(long)]
        autocorrect: Option<u8>,
    },
    /// Get tags for a track by a user
    GetTags {
        #[arg(long)]
        artist: String,
        #[arg(long)]
        track: String,
        #[arg(long)]
        user: Option<String>,
        #[arg(long)]
        autocorrect: Option<u8>,
    },
    /// Get top tags for a track
    GetTopTags {
        #[arg(long)]
        artist: String,
        #[arg(long)]
        track: String,
        #[arg(long)]
        autocorrect: Option<u8>,
    },
    /// Add tags to a track (requires auth)
    AddTags {
        #[arg(long)]
        artist: String,
        #[arg(long)]
        track: String,
        /// Comma-separated tags (max 10)
        #[arg(long)]
        tags: String,
    },
    /// Remove a tag from a track (requires auth)
    RemoveTag {
        #[arg(long)]
        artist: String,
        #[arg(long)]
        track: String,
        #[arg(long)]
        tag: String,
    },
    /// Love a track (requires auth)
    Love {
        #[arg(long)]
        artist: String,
        #[arg(long)]
        track: String,
    },
    /// Unlove a track (requires auth)
    Unlove {
        #[arg(long)]
        artist: String,
        #[arg(long)]
        track: String,
    },
    /// Update now playing (requires auth)
    UpdateNowPlaying {
        #[arg(long)]
        artist: String,
        #[arg(long)]
        track: String,
        #[arg(long)]
        album: Option<String>,
        #[arg(long)]
        track_number: Option<u32>,
        #[arg(long)]
        duration: Option<u32>,
        #[arg(long)]
        album_artist: Option<String>,
    },
    /// Scrobble a track (requires auth)
    Scrobble {
        #[arg(long)]
        artist: String,
        #[arg(long)]
        track: String,
        /// Unix timestamp of when the track was played
        #[arg(long)]
        timestamp: String,
        #[arg(long)]
        album: Option<String>,
        #[arg(long)]
        track_number: Option<u32>,
        #[arg(long)]
        duration: Option<u32>,
        #[arg(long)]
        album_artist: Option<String>,
    },
    /// Search for a track
    Search {
        #[arg(long)]
        track: String,
        #[arg(long)]
        artist: Option<String>,
        #[arg(long)]
        limit: Option<u32>,
        #[arg(long)]
        page: Option<u32>,
    },
}

pub async fn handle(
    client: &crate::client::LastFmClient,
    cmd: TrackCommands,
) -> crate::client::Result<()> {
    let result = match cmd {
        TrackCommands::GetInfo {
            artist,
            track,
            mbid,
            username,
            autocorrect,
        } => {
            let autocorrect_str = autocorrect.map(|v| v.to_string());
            let mut params: Vec<(&str, &str)> = vec![
                ("method", "track.getInfo"),
                ("artist", &artist),
                ("track", &track),
            ];
            if let Some(ref v) = mbid {
                params.push(("mbid", v));
            }
            if let Some(ref v) = username {
                params.push(("username", v));
            }
            if let Some(ref v) = autocorrect_str {
                params.push(("autocorrect", v));
            }
            client.get(&params).await?
        }
        TrackCommands::GetCorrection { artist, track } => {
            let params = vec![
                ("method", "track.getCorrection"),
                ("artist", &artist),
                ("track", &track),
            ];
            client.get(&params).await?
        }
        TrackCommands::GetSimilar {
            artist,
            track,
            mbid,
            limit,
            autocorrect,
        } => {
            let limit_str = limit.map(|v| v.to_string());
            let autocorrect_str = autocorrect.map(|v| v.to_string());
            let mut params: Vec<(&str, &str)> = vec![
                ("method", "track.getSimilar"),
                ("artist", &artist),
                ("track", &track),
            ];
            if let Some(ref v) = mbid {
                params.push(("mbid", v));
            }
            if let Some(ref v) = limit_str {
                params.push(("limit", v));
            }
            if let Some(ref v) = autocorrect_str {
                params.push(("autocorrect", v));
            }
            client.get(&params).await?
        }
        TrackCommands::GetTags {
            artist,
            track,
            user,
            autocorrect,
        } => {
            let autocorrect_str = autocorrect.map(|v| v.to_string());
            let mut params: Vec<(&str, &str)> = vec![
                ("method", "track.getTags"),
                ("artist", &artist),
                ("track", &track),
            ];
            if let Some(ref v) = user {
                params.push(("user", v));
            }
            if let Some(ref v) = autocorrect_str {
                params.push(("autocorrect", v));
            }
            if user.is_some() {
                client.get(&params).await?
            } else {
                client.get_auth(&params).await?
            }
        }
        TrackCommands::GetTopTags {
            artist,
            track,
            autocorrect,
        } => {
            let autocorrect_str = autocorrect.map(|v| v.to_string());
            let mut params: Vec<(&str, &str)> = vec![
                ("method", "track.getTopTags"),
                ("artist", &artist),
                ("track", &track),
            ];
            if let Some(ref v) = autocorrect_str {
                params.push(("autocorrect", v));
            }
            client.get(&params).await?
        }
        TrackCommands::AddTags {
            artist,
            track,
            tags,
        } => {
            let params = vec![
                ("method", "track.addTags"),
                ("artist", &artist),
                ("track", &track),
                ("tags", &tags),
            ];
            client.post_signed(&params).await?
        }
        TrackCommands::RemoveTag { artist, track, tag } => {
            let params = vec![
                ("method", "track.removeTag"),
                ("artist", &artist),
                ("track", &track),
                ("tag", &tag),
            ];
            client.post_signed(&params).await?
        }
        TrackCommands::Love { artist, track } => {
            let params = vec![
                ("method", "track.love"),
                ("artist", &artist),
                ("track", &track),
            ];
            client.post_signed(&params).await?
        }
        TrackCommands::Unlove { artist, track } => {
            let params = vec![
                ("method", "track.unlove"),
                ("artist", &artist),
                ("track", &track),
            ];
            client.post_signed(&params).await?
        }
        TrackCommands::UpdateNowPlaying {
            artist,
            track,
            album,
            track_number,
            duration,
            album_artist,
        } => {
            let track_number_str = track_number.map(|v| v.to_string());
            let duration_str = duration.map(|v| v.to_string());
            let mut params: Vec<(&str, &str)> = vec![
                ("method", "track.updateNowPlaying"),
                ("artist", &artist),
                ("track", &track),
            ];
            if let Some(ref v) = album {
                params.push(("album", v));
            }
            if let Some(ref v) = track_number_str {
                params.push(("trackNumber", v));
            }
            if let Some(ref v) = duration_str {
                params.push(("duration", v));
            }
            if let Some(ref v) = album_artist {
                params.push(("albumArtist", v));
            }
            client.post_signed(&params).await?
        }
        TrackCommands::Scrobble {
            artist,
            track,
            timestamp,
            album,
            track_number,
            duration,
            album_artist,
        } => {
            let track_number_str = track_number.map(|v| v.to_string());
            let duration_str = duration.map(|v| v.to_string());
            let mut params: Vec<(&str, &str)> = vec![
                ("method", "track.scrobble"),
                ("artist", &artist),
                ("track", &track),
                ("timestamp", &timestamp),
            ];
            if let Some(ref v) = album {
                params.push(("album", v));
            }
            if let Some(ref v) = track_number_str {
                params.push(("trackNumber", v));
            }
            if let Some(ref v) = duration_str {
                params.push(("duration", v));
            }
            if let Some(ref v) = album_artist {
                params.push(("albumArtist", v));
            }
            client.post_signed(&params).await?
        }
        TrackCommands::Search {
            track,
            artist,
            limit,
            page,
        } => {
            let limit_str = limit.map(|v| v.to_string());
            let page_str = page.map(|v| v.to_string());
            let mut params: Vec<(&str, &str)> = vec![("method", "track.search"), ("track", &track)];
            if let Some(ref v) = artist {
                params.push(("artist", v));
            }
            if let Some(ref v) = limit_str {
                params.push(("limit", v));
            }
            if let Some(ref v) = page_str {
                params.push(("page", v));
            }
            client.get(&params).await?
        }
    };

    println!("{}", serde_json::to_string_pretty(&result)?);
    Ok(())
}
