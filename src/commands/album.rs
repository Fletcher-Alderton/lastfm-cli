use clap::Subcommand;

#[derive(Subcommand)]
pub enum AlbumCommands {
    /// Get info about an album
    GetInfo {
        /// Artist name
        #[arg(long)]
        artist: String,
        /// Album name
        #[arg(long)]
        album: String,
        /// MusicBrainz ID (optional)
        #[arg(long)]
        mbid: Option<String>,
        /// Username for user-specific data
        #[arg(long)]
        username: Option<String>,
        /// Language for biography (ISO 639 alpha-2)
        #[arg(long)]
        lang: Option<String>,
        /// Autocorrect artist name (0|1)
        #[arg(long)]
        autocorrect: Option<u8>,
    },
    /// Get tags for an album by a user
    GetTags {
        #[arg(long)]
        artist: String,
        #[arg(long)]
        album: String,
        /// User who tagged
        #[arg(long)]
        user: Option<String>,
        #[arg(long)]
        autocorrect: Option<u8>,
    },
    /// Get top tags for an album
    GetTopTags {
        #[arg(long)]
        artist: String,
        #[arg(long)]
        album: String,
        #[arg(long)]
        autocorrect: Option<u8>,
    },
    /// Add tags to an album (requires auth)
    AddTags {
        #[arg(long)]
        artist: String,
        #[arg(long)]
        album: String,
        /// Comma-separated tags (max 10)
        #[arg(long)]
        tags: String,
    },
    /// Remove a tag from an album (requires auth)
    RemoveTag {
        #[arg(long)]
        artist: String,
        #[arg(long)]
        album: String,
        #[arg(long)]
        tag: String,
    },
    /// Search for an album
    Search {
        /// Album name to search for
        #[arg(long)]
        album: String,
        #[arg(long)]
        limit: Option<u32>,
        #[arg(long)]
        page: Option<u32>,
    },
}

pub async fn handle(
    client: &crate::client::LastFmClient,
    cmd: AlbumCommands,
) -> crate::client::Result<()> {
    match cmd {
        AlbumCommands::GetInfo {
            artist,
            album,
            mbid,
            username,
            lang,
            autocorrect,
        } => {
            let autocorrect_str = autocorrect.map(|v| v.to_string());
            let mut params: Vec<(&str, &str)> = vec![
                ("method", "album.getInfo"),
                ("artist", &artist),
                ("album", &album),
            ];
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
            let result = client.get(&params).await?;
            println!("{}", serde_json::to_string_pretty(&result)?);
        }
        AlbumCommands::GetTags {
            artist,
            album,
            user,
            autocorrect,
        } => {
            let autocorrect_str = autocorrect.map(|v| v.to_string());
            let mut params: Vec<(&str, &str)> = vec![
                ("method", "album.getTags"),
                ("artist", &artist),
                ("album", &album),
            ];
            if let Some(ref v) = user {
                params.push(("user", v));
            }
            if let Some(ref v) = autocorrect_str {
                params.push(("autocorrect", v));
            }
            let result = if user.is_some() {
                client.get(&params).await?
            } else {
                client.get_auth(&params).await?
            };
            println!("{}", serde_json::to_string_pretty(&result)?);
        }
        AlbumCommands::GetTopTags {
            artist,
            album,
            autocorrect,
        } => {
            let autocorrect_str = autocorrect.map(|v| v.to_string());
            let mut params: Vec<(&str, &str)> = vec![
                ("method", "album.getTopTags"),
                ("artist", &artist),
                ("album", &album),
            ];
            if let Some(ref v) = autocorrect_str {
                params.push(("autocorrect", v));
            }
            let result = client.get(&params).await?;
            println!("{}", serde_json::to_string_pretty(&result)?);
        }
        AlbumCommands::AddTags {
            artist,
            album,
            tags,
        } => {
            let params: Vec<(&str, &str)> = vec![
                ("method", "album.addTags"),
                ("artist", &artist),
                ("album", &album),
                ("tags", &tags),
            ];
            let result = client.post_signed(&params).await?;
            println!("{}", serde_json::to_string_pretty(&result)?);
        }
        AlbumCommands::RemoveTag { artist, album, tag } => {
            let params: Vec<(&str, &str)> = vec![
                ("method", "album.removeTag"),
                ("artist", &artist),
                ("album", &album),
                ("tag", &tag),
            ];
            let result = client.post_signed(&params).await?;
            println!("{}", serde_json::to_string_pretty(&result)?);
        }
        AlbumCommands::Search { album, limit, page } => {
            let limit_str = limit.map(|v| v.to_string());
            let page_str = page.map(|v| v.to_string());
            let mut params: Vec<(&str, &str)> = vec![("method", "album.search"), ("album", &album)];
            if let Some(ref v) = limit_str {
                params.push(("limit", v));
            }
            if let Some(ref v) = page_str {
                params.push(("page", v));
            }
            let result = client.get(&params).await?;
            println!("{}", serde_json::to_string_pretty(&result)?);
        }
    }
    Ok(())
}
