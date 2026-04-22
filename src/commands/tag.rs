use clap::Subcommand;

#[derive(Subcommand)]
#[allow(clippy::enum_variant_names)]
pub enum TagCommands {
    /// Get the metadata for a tag.
    GetInfo {
        #[arg(long)]
        tag: String,
        #[arg(long)]
        lang: Option<String>,
    },
    /// Search for tags similar to a given tag.
    GetSimilar {
        #[arg(long)]
        tag: String,
    },
    /// Get the top albums tagged by this tag.
    GetTopAlbums {
        #[arg(long)]
        tag: String,
        #[arg(long)]
        limit: Option<u32>,
        #[arg(long)]
        page: Option<u32>,
    },
    /// Get the top artists tagged by this tag.
    GetTopArtists {
        #[arg(long)]
        tag: String,
        #[arg(long)]
        limit: Option<u32>,
        #[arg(long)]
        page: Option<u32>,
    },
    /// Fetches the top global tags on Last.fm.
    GetTopTags,
    /// Get the top tracks tagged by this tag.
    GetTopTracks {
        #[arg(long)]
        tag: String,
        #[arg(long)]
        limit: Option<u32>,
        #[arg(long)]
        page: Option<u32>,
    },
    /// Get a list of available charts for a tag.
    GetWeeklyChartList {
        #[arg(long)]
        tag: String,
    },
}

pub async fn handle(
    client: &crate::client::LastFmClient,
    cmd: TagCommands,
) -> crate::client::Result<()> {
    match cmd {
        TagCommands::GetInfo { tag, lang } => {
            let mut params = vec![("method", "tag.getInfo"), ("tag", &tag)];
            if let Some(ref l) = lang {
                params.push(("lang", l));
            }
            let result = client.get(&params).await?;
            println!("{}", serde_json::to_string_pretty(&result)?);
        }
        TagCommands::GetSimilar { tag } => {
            let params = vec![("method", "tag.getSimilar"), ("tag", &tag)];
            let result = client.get(&params).await?;
            println!("{}", serde_json::to_string_pretty(&result)?);
        }
        TagCommands::GetTopAlbums { tag, limit, page } => {
            let limit_str = limit.map(|v| v.to_string());
            let page_str = page.map(|v| v.to_string());
            let mut params = vec![("method", "tag.getTopAlbums"), ("tag", &tag)];
            if let Some(ref l) = limit_str {
                params.push(("limit", l));
            }
            if let Some(ref p) = page_str {
                params.push(("page", p));
            }
            let result = client.get(&params).await?;
            println!("{}", serde_json::to_string_pretty(&result)?);
        }
        TagCommands::GetTopArtists { tag, limit, page } => {
            let limit_str = limit.map(|v| v.to_string());
            let page_str = page.map(|v| v.to_string());
            let mut params = vec![("method", "tag.getTopArtists"), ("tag", &tag)];
            if let Some(ref l) = limit_str {
                params.push(("limit", l));
            }
            if let Some(ref p) = page_str {
                params.push(("page", p));
            }
            let result = client.get(&params).await?;
            println!("{}", serde_json::to_string_pretty(&result)?);
        }
        TagCommands::GetTopTags => {
            let params = vec![("method", "tag.getTopTags")];
            let result = client.get(&params).await?;
            println!("{}", serde_json::to_string_pretty(&result)?);
        }
        TagCommands::GetTopTracks { tag, limit, page } => {
            let limit_str = limit.map(|v| v.to_string());
            let page_str = page.map(|v| v.to_string());
            let mut params = vec![("method", "tag.getTopTracks"), ("tag", &tag)];
            if let Some(ref l) = limit_str {
                params.push(("limit", l));
            }
            if let Some(ref p) = page_str {
                params.push(("page", p));
            }
            let result = client.get(&params).await?;
            println!("{}", serde_json::to_string_pretty(&result)?);
        }
        TagCommands::GetWeeklyChartList { tag } => {
            let params = vec![("method", "tag.getWeeklyChartList"), ("tag", &tag)];
            let result = client.get(&params).await?;
            println!("{}", serde_json::to_string_pretty(&result)?);
        }
    }
    Ok(())
}
