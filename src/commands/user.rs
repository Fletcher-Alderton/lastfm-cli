use clap::Subcommand;

#[derive(Subcommand)]
#[allow(clippy::enum_variant_names)]
pub enum UserCommands {
    /// Get information about a user profile.
    GetInfo {
        #[arg(long)]
        user: String,
    },
    /// Get a list of the user's friends on Last.fm.
    GetFriends {
        #[arg(long)]
        user: String,
        #[arg(long)]
        limit: Option<u32>,
        #[arg(long)]
        page: Option<u32>,
    },
    /// Get the loved tracks for a user.
    GetLovedTracks {
        #[arg(long)]
        user: String,
        #[arg(long)]
        limit: Option<u32>,
        #[arg(long)]
        page: Option<u32>,
    },
    /// Get the user's personal tags for a given tagging type.
    GetPersonalTags {
        #[arg(long)]
        user: String,
        #[arg(long)]
        tag: String,
        /// One of: artist, album, track
        #[arg(long)]
        taggingtype: String,
        #[arg(long)]
        limit: Option<u32>,
        #[arg(long)]
        page: Option<u32>,
    },
    /// Get a list of the recent tracks listened to by the user.
    GetRecentTracks {
        #[arg(long)]
        user: String,
        #[arg(long)]
        limit: Option<u32>,
        #[arg(long)]
        page: Option<u32>,
        #[arg(long)]
        from: Option<String>,
        #[arg(long)]
        to: Option<String>,
        #[arg(long)]
        extended: Option<u8>,
    },
    /// Get the top albums listened to by the user.
    GetTopAlbums {
        #[arg(long)]
        user: String,
        /// overall | 7day | 1month | 3month | 6month | 12month
        #[arg(long)]
        period: Option<String>,
        #[arg(long)]
        limit: Option<u32>,
        #[arg(long)]
        page: Option<u32>,
    },
    /// Get the top artists listened to by the user.
    GetTopArtists {
        #[arg(long)]
        user: String,
        #[arg(long)]
        period: Option<String>,
        #[arg(long)]
        limit: Option<u32>,
        #[arg(long)]
        page: Option<u32>,
    },
    /// Get the top tags used by the user.
    GetTopTags {
        #[arg(long)]
        user: String,
        #[arg(long)]
        limit: Option<u32>,
    },
    /// Get the top tracks listened to by the user.
    GetTopTracks {
        #[arg(long)]
        user: String,
        #[arg(long)]
        period: Option<String>,
        #[arg(long)]
        limit: Option<u32>,
        #[arg(long)]
        page: Option<u32>,
    },
    /// Get an album chart for the user over a weekly time range.
    GetWeeklyAlbumChart {
        #[arg(long)]
        user: String,
        #[arg(long)]
        from: Option<String>,
        #[arg(long)]
        to: Option<String>,
    },
    /// Get an artist chart for the user over a weekly time range.
    GetWeeklyArtistChart {
        #[arg(long)]
        user: String,
        #[arg(long)]
        from: Option<String>,
        #[arg(long)]
        to: Option<String>,
    },
    /// Get a list of available weekly charts for the user.
    GetWeeklyChartList {
        #[arg(long)]
        user: String,
    },
    /// Get a track chart for the user over a weekly time range.
    GetWeeklyTrackChart {
        #[arg(long)]
        user: String,
        #[arg(long)]
        from: Option<String>,
        #[arg(long)]
        to: Option<String>,
    },
}

pub async fn handle(
    client: &crate::client::LastFmClient,
    cmd: UserCommands,
) -> crate::client::Result<()> {
    match cmd {
        UserCommands::GetInfo { user } => {
            let params = vec![("method", "user.getInfo"), ("user", &user)];
            let result = client.get(&params).await?;
            println!("{}", serde_json::to_string_pretty(&result)?);
        }
        UserCommands::GetFriends { user, limit, page } => {
            let limit_str = limit.map(|v| v.to_string());
            let page_str = page.map(|v| v.to_string());
            let mut params = vec![("method", "user.getFriends"), ("user", &user)];
            if let Some(ref l) = limit_str {
                params.push(("limit", l));
            }
            if let Some(ref p) = page_str {
                params.push(("page", p));
            }
            let result = client.get(&params).await?;
            println!("{}", serde_json::to_string_pretty(&result)?);
        }
        UserCommands::GetLovedTracks { user, limit, page } => {
            let limit_str = limit.map(|v| v.to_string());
            let page_str = page.map(|v| v.to_string());
            let mut params = vec![("method", "user.getLovedTracks"), ("user", &user)];
            if let Some(ref l) = limit_str {
                params.push(("limit", l));
            }
            if let Some(ref p) = page_str {
                params.push(("page", p));
            }
            let result = client.get(&params).await?;
            println!("{}", serde_json::to_string_pretty(&result)?);
        }
        UserCommands::GetPersonalTags {
            user,
            tag,
            taggingtype,
            limit,
            page,
        } => {
            let limit_str = limit.map(|v| v.to_string());
            let page_str = page.map(|v| v.to_string());
            let mut params = vec![
                ("method", "user.getPersonalTags"),
                ("user", &user),
                ("tag", &tag),
                ("taggingtype", &taggingtype),
            ];
            if let Some(ref l) = limit_str {
                params.push(("limit", l));
            }
            if let Some(ref p) = page_str {
                params.push(("page", p));
            }
            let result = client.get(&params).await?;
            println!("{}", serde_json::to_string_pretty(&result)?);
        }
        UserCommands::GetRecentTracks {
            user,
            limit,
            page,
            from,
            to,
            extended,
        } => {
            let limit_str = limit.map(|v| v.to_string());
            let page_str = page.map(|v| v.to_string());
            let extended_str = extended.map(|v| v.to_string());
            let mut params = vec![("method", "user.getRecentTracks"), ("user", &user)];
            if let Some(ref l) = limit_str {
                params.push(("limit", l));
            }
            if let Some(ref p) = page_str {
                params.push(("page", p));
            }
            if let Some(ref f) = from {
                params.push(("from", f));
            }
            if let Some(ref t) = to {
                params.push(("to", t));
            }
            if let Some(ref e) = extended_str {
                params.push(("extended", e));
            }
            let result = client.get(&params).await?;
            println!("{}", serde_json::to_string_pretty(&result)?);
        }
        UserCommands::GetTopAlbums {
            user,
            period,
            limit,
            page,
        } => {
            let limit_str = limit.map(|v| v.to_string());
            let page_str = page.map(|v| v.to_string());
            let mut params = vec![("method", "user.getTopAlbums"), ("user", &user)];
            if let Some(ref p) = period {
                params.push(("period", p));
            }
            if let Some(ref l) = limit_str {
                params.push(("limit", l));
            }
            if let Some(ref p) = page_str {
                params.push(("page", p));
            }
            let result = client.get(&params).await?;
            println!("{}", serde_json::to_string_pretty(&result)?);
        }
        UserCommands::GetTopArtists {
            user,
            period,
            limit,
            page,
        } => {
            let limit_str = limit.map(|v| v.to_string());
            let page_str = page.map(|v| v.to_string());
            let mut params = vec![("method", "user.getTopArtists"), ("user", &user)];
            if let Some(ref p) = period {
                params.push(("period", p));
            }
            if let Some(ref l) = limit_str {
                params.push(("limit", l));
            }
            if let Some(ref p) = page_str {
                params.push(("page", p));
            }
            let result = client.get(&params).await?;
            println!("{}", serde_json::to_string_pretty(&result)?);
        }
        UserCommands::GetTopTags { user, limit } => {
            let limit_str = limit.map(|v| v.to_string());
            let mut params = vec![("method", "user.getTopTags"), ("user", &user)];
            if let Some(ref l) = limit_str {
                params.push(("limit", l));
            }
            let result = client.get(&params).await?;
            println!("{}", serde_json::to_string_pretty(&result)?);
        }
        UserCommands::GetTopTracks {
            user,
            period,
            limit,
            page,
        } => {
            let limit_str = limit.map(|v| v.to_string());
            let page_str = page.map(|v| v.to_string());
            let mut params = vec![("method", "user.getTopTracks"), ("user", &user)];
            if let Some(ref p) = period {
                params.push(("period", p));
            }
            if let Some(ref l) = limit_str {
                params.push(("limit", l));
            }
            if let Some(ref p) = page_str {
                params.push(("page", p));
            }
            let result = client.get(&params).await?;
            println!("{}", serde_json::to_string_pretty(&result)?);
        }
        UserCommands::GetWeeklyAlbumChart { user, from, to } => {
            let mut params = vec![("method", "user.getWeeklyAlbumChart"), ("user", &user)];
            if let Some(ref f) = from {
                params.push(("from", f));
            }
            if let Some(ref t) = to {
                params.push(("to", t));
            }
            let result = client.get(&params).await?;
            println!("{}", serde_json::to_string_pretty(&result)?);
        }
        UserCommands::GetWeeklyArtistChart { user, from, to } => {
            let mut params = vec![("method", "user.getWeeklyArtistChart"), ("user", &user)];
            if let Some(ref f) = from {
                params.push(("from", f));
            }
            if let Some(ref t) = to {
                params.push(("to", t));
            }
            let result = client.get(&params).await?;
            println!("{}", serde_json::to_string_pretty(&result)?);
        }
        UserCommands::GetWeeklyChartList { user } => {
            let params = vec![("method", "user.getWeeklyChartList"), ("user", &user)];
            let result = client.get(&params).await?;
            println!("{}", serde_json::to_string_pretty(&result)?);
        }
        UserCommands::GetWeeklyTrackChart { user, from, to } => {
            let mut params = vec![("method", "user.getWeeklyTrackChart"), ("user", &user)];
            if let Some(ref f) = from {
                params.push(("from", f));
            }
            if let Some(ref t) = to {
                params.push(("to", t));
            }
            let result = client.get(&params).await?;
            println!("{}", serde_json::to_string_pretty(&result)?);
        }
    }
    Ok(())
}
