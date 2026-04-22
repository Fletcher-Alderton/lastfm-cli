use clap::Subcommand;

#[derive(Subcommand)]
pub enum ArtistCommands {
    /// Get info about an artist
    GetInfo {
        #[arg(long)]
        artist: String,
        #[arg(long)]
        mbid: Option<String>,
        #[arg(long)]
        username: Option<String>,
        #[arg(long)]
        lang: Option<String>,
        #[arg(long)]
        autocorrect: Option<u8>,
    },
    /// Get a correction for an artist name
    GetCorrection {
        #[arg(long)]
        artist: String,
    },
    /// Get similar artists
    GetSimilar {
        #[arg(long)]
        artist: String,
        #[arg(long)]
        mbid: Option<String>,
        #[arg(long)]
        limit: Option<u32>,
        #[arg(long)]
        autocorrect: Option<u8>,
    },
    /// Get tags for an artist by a user
    GetTags {
        #[arg(long)]
        artist: String,
        #[arg(long)]
        user: Option<String>,
        #[arg(long)]
        autocorrect: Option<u8>,
    },
    /// Get top albums for an artist
    GetTopAlbums {
        #[arg(long)]
        artist: String,
        #[arg(long)]
        mbid: Option<String>,
        #[arg(long)]
        limit: Option<u32>,
        #[arg(long)]
        page: Option<u32>,
        #[arg(long)]
        autocorrect: Option<u8>,
    },
    /// Get top tags for an artist
    GetTopTags {
        #[arg(long)]
        artist: String,
        #[arg(long)]
        mbid: Option<String>,
        #[arg(long)]
        autocorrect: Option<u8>,
    },
    /// Get top tracks for an artist
    GetTopTracks {
        #[arg(long)]
        artist: String,
        #[arg(long)]
        mbid: Option<String>,
        #[arg(long)]
        limit: Option<u32>,
        #[arg(long)]
        page: Option<u32>,
        #[arg(long)]
        autocorrect: Option<u8>,
    },
    /// Add tags to an artist (requires auth)
    AddTags {
        #[arg(long)]
        artist: String,
        /// Comma-separated tags (max 10)
        #[arg(long)]
        tags: String,
    },
    /// Remove a tag from an artist (requires auth)
    RemoveTag {
        #[arg(long)]
        artist: String,
        #[arg(long)]
        tag: String,
    },
    /// Search for an artist
    Search {
        #[arg(long)]
        artist: String,
        #[arg(long)]
        limit: Option<u32>,
        #[arg(long)]
        page: Option<u32>,
    },
}

pub async fn handle(
    client: &crate::client::LastFmClient,
    cmd: ArtistCommands,
) -> crate::client::Result<()> {
    match cmd {
        ArtistCommands::GetInfo {
            artist,
            mbid,
            username,
            lang,
            autocorrect,
        } => {
            let autocorrect_str = autocorrect.map(|v| v.to_string());
            let mut params: Vec<(&str, &str)> =
                vec![("method", "artist.getInfo"), ("artist", &artist)];
            if let Some(ref v) = mbid {
                params.push(("mbid", v));
            }
            if let Some(ref v) = username {
                params.push(("username", v));
            }
            if let Some(ref v) = lang {
                params.push(("lang", v));
            }
            if let Some(ref v) = autocorrect_str {
                params.push(("autocorrect", v));
            }
            let json = client.get(&params).await?;
            println!("{}", serde_json::to_string_pretty(&json)?);
        }
        ArtistCommands::GetCorrection { artist } => {
            let params = vec![
                ("method", "artist.getCorrection"),
                ("artist", artist.as_str()),
            ];
            let json = client.get(&params).await?;
            println!("{}", serde_json::to_string_pretty(&json)?);
        }
        ArtistCommands::GetSimilar {
            artist,
            mbid,
            limit,
            autocorrect,
        } => {
            let limit_str = limit.map(|v| v.to_string());
            let autocorrect_str = autocorrect.map(|v| v.to_string());
            let mut params: Vec<(&str, &str)> =
                vec![("method", "artist.getSimilar"), ("artist", &artist)];
            if let Some(ref v) = mbid {
                params.push(("mbid", v));
            }
            if let Some(ref v) = limit_str {
                params.push(("limit", v));
            }
            if let Some(ref v) = autocorrect_str {
                params.push(("autocorrect", v));
            }
            let json = client.get(&params).await?;
            println!("{}", serde_json::to_string_pretty(&json)?);
        }
        ArtistCommands::GetTags {
            artist,
            user,
            autocorrect,
        } => {
            let autocorrect_str = autocorrect.map(|v| v.to_string());
            let mut params: Vec<(&str, &str)> =
                vec![("method", "artist.getTags"), ("artist", &artist)];
            if let Some(ref v) = user {
                params.push(("user", v));
            }
            if let Some(ref v) = autocorrect_str {
                params.push(("autocorrect", v));
            }
            let json = if user.is_some() {
                client.get(&params).await?
            } else {
                client.get_auth(&params).await?
            };
            println!("{}", serde_json::to_string_pretty(&json)?);
        }
        ArtistCommands::GetTopAlbums {
            artist,
            mbid,
            limit,
            page,
            autocorrect,
        } => {
            let limit_str = limit.map(|v| v.to_string());
            let page_str = page.map(|v| v.to_string());
            let autocorrect_str = autocorrect.map(|v| v.to_string());
            let mut params: Vec<(&str, &str)> =
                vec![("method", "artist.getTopAlbums"), ("artist", &artist)];
            if let Some(ref v) = mbid {
                params.push(("mbid", v));
            }
            if let Some(ref v) = limit_str {
                params.push(("limit", v));
            }
            if let Some(ref v) = page_str {
                params.push(("page", v));
            }
            if let Some(ref v) = autocorrect_str {
                params.push(("autocorrect", v));
            }
            let json = client.get(&params).await?;
            println!("{}", serde_json::to_string_pretty(&json)?);
        }
        ArtistCommands::GetTopTags {
            artist,
            mbid,
            autocorrect,
        } => {
            let autocorrect_str = autocorrect.map(|v| v.to_string());
            let mut params: Vec<(&str, &str)> =
                vec![("method", "artist.getTopTags"), ("artist", &artist)];
            if let Some(ref v) = mbid {
                params.push(("mbid", v));
            }
            if let Some(ref v) = autocorrect_str {
                params.push(("autocorrect", v));
            }
            let json = client.get(&params).await?;
            println!("{}", serde_json::to_string_pretty(&json)?);
        }
        ArtistCommands::GetTopTracks {
            artist,
            mbid,
            limit,
            page,
            autocorrect,
        } => {
            let limit_str = limit.map(|v| v.to_string());
            let page_str = page.map(|v| v.to_string());
            let autocorrect_str = autocorrect.map(|v| v.to_string());
            let mut params: Vec<(&str, &str)> =
                vec![("method", "artist.getTopTracks"), ("artist", &artist)];
            if let Some(ref v) = mbid {
                params.push(("mbid", v));
            }
            if let Some(ref v) = limit_str {
                params.push(("limit", v));
            }
            if let Some(ref v) = page_str {
                params.push(("page", v));
            }
            if let Some(ref v) = autocorrect_str {
                params.push(("autocorrect", v));
            }
            let json = client.get(&params).await?;
            println!("{}", serde_json::to_string_pretty(&json)?);
        }
        ArtistCommands::AddTags { artist, tags } => {
            let params = vec![
                ("method", "artist.addTags"),
                ("artist", artist.as_str()),
                ("tags", tags.as_str()),
            ];
            let json = client.post_signed(&params).await?;
            println!("{}", serde_json::to_string_pretty(&json)?);
        }
        ArtistCommands::RemoveTag { artist, tag } => {
            let params = vec![
                ("method", "artist.removeTag"),
                ("artist", artist.as_str()),
                ("tag", tag.as_str()),
            ];
            let json = client.post_signed(&params).await?;
            println!("{}", serde_json::to_string_pretty(&json)?);
        }
        ArtistCommands::Search {
            artist,
            limit,
            page,
        } => {
            let limit_str = limit.map(|v| v.to_string());
            let page_str = page.map(|v| v.to_string());
            let mut params: Vec<(&str, &str)> =
                vec![("method", "artist.search"), ("artist", &artist)];
            if let Some(ref v) = limit_str {
                params.push(("limit", v));
            }
            if let Some(ref v) = page_str {
                params.push(("page", v));
            }
            let json = client.get(&params).await?;
            println!("{}", serde_json::to_string_pretty(&json)?);
        }
    }
    Ok(())
}
