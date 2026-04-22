use clap::Subcommand;

#[derive(Subcommand)]
pub enum GeoCommands {
    /// Get the most popular artists by country.
    GetTopArtists {
        #[arg(long)]
        country: String,
        #[arg(long)]
        limit: Option<u32>,
        #[arg(long)]
        page: Option<u32>,
    },
    /// Get the most popular tracks by country and optionally location.
    GetTopTracks {
        #[arg(long)]
        country: String,
        #[arg(long)]
        limit: Option<u32>,
        #[arg(long)]
        page: Option<u32>,
        #[arg(long)]
        location: Option<String>,
    },
}

pub async fn handle(
    client: &crate::client::LastFmClient,
    cmd: GeoCommands,
) -> crate::client::Result<()> {
    match cmd {
        GeoCommands::GetTopArtists {
            country,
            limit,
            page,
        } => {
            let limit_str = limit.map(|v| v.to_string());
            let page_str = page.map(|v| v.to_string());
            let mut params = vec![("method", "geo.getTopArtists"), ("country", &country)];
            if let Some(ref l) = limit_str {
                params.push(("limit", l));
            }
            if let Some(ref p) = page_str {
                params.push(("page", p));
            }
            let result = client.get(&params).await?;
            println!("{}", serde_json::to_string_pretty(&result)?);
        }
        GeoCommands::GetTopTracks {
            country,
            limit,
            page,
            location,
        } => {
            let limit_str = limit.map(|v| v.to_string());
            let page_str = page.map(|v| v.to_string());
            let mut params = vec![("method", "geo.getTopTracks"), ("country", &country)];
            if let Some(ref l) = limit_str {
                params.push(("limit", l));
            }
            if let Some(ref p) = page_str {
                params.push(("page", p));
            }
            if let Some(ref loc) = location {
                params.push(("location", loc));
            }
            let result = client.get(&params).await?;
            println!("{}", serde_json::to_string_pretty(&result)?);
        }
    }
    Ok(())
}
