use clap::Subcommand;

#[derive(Subcommand)]
#[allow(clippy::enum_variant_names)]
pub enum ChartCommands {
    /// Get the top artists chart.
    GetTopArtists {
        #[arg(long)]
        limit: Option<u32>,
        #[arg(long)]
        page: Option<u32>,
    },
    /// Get the top tags chart.
    GetTopTags {
        #[arg(long)]
        limit: Option<u32>,
        #[arg(long)]
        page: Option<u32>,
    },
    /// Get the top tracks chart.
    GetTopTracks {
        #[arg(long)]
        limit: Option<u32>,
        #[arg(long)]
        page: Option<u32>,
    },
}

pub async fn handle(
    client: &crate::client::LastFmClient,
    cmd: ChartCommands,
) -> crate::client::Result<()> {
    match cmd {
        ChartCommands::GetTopArtists { limit, page } => {
            let limit_str = limit.map(|v| v.to_string());
            let page_str = page.map(|v| v.to_string());
            let mut params = vec![("method", "chart.getTopArtists")];
            if let Some(ref l) = limit_str {
                params.push(("limit", l));
            }
            if let Some(ref p) = page_str {
                params.push(("page", p));
            }
            let result = client.get(&params).await?;
            println!("{}", serde_json::to_string_pretty(&result)?);
        }
        ChartCommands::GetTopTags { limit, page } => {
            let limit_str = limit.map(|v| v.to_string());
            let page_str = page.map(|v| v.to_string());
            let mut params = vec![("method", "chart.getTopTags")];
            if let Some(ref l) = limit_str {
                params.push(("limit", l));
            }
            if let Some(ref p) = page_str {
                params.push(("page", p));
            }
            let result = client.get(&params).await?;
            println!("{}", serde_json::to_string_pretty(&result)?);
        }
        ChartCommands::GetTopTracks { limit, page } => {
            let limit_str = limit.map(|v| v.to_string());
            let page_str = page.map(|v| v.to_string());
            let mut params = vec![("method", "chart.getTopTracks")];
            if let Some(ref l) = limit_str {
                params.push(("limit", l));
            }
            if let Some(ref p) = page_str {
                params.push(("page", p));
            }
            let result = client.get(&params).await?;
            println!("{}", serde_json::to_string_pretty(&result)?);
        }
    }
    Ok(())
}
