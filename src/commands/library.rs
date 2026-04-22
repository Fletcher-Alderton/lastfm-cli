use clap::Subcommand;

#[derive(Subcommand)]
pub enum LibraryCommands {
    /// Get a list of all the artists in a user's library.
    GetArtists {
        #[arg(long)]
        user: String,
        #[arg(long)]
        limit: Option<u32>,
        #[arg(long)]
        page: Option<u32>,
    },
}

pub async fn handle(
    client: &crate::client::LastFmClient,
    cmd: LibraryCommands,
) -> crate::client::Result<()> {
    match cmd {
        LibraryCommands::GetArtists { user, limit, page } => {
            let limit_str = limit.map(|v| v.to_string());
            let page_str = page.map(|v| v.to_string());
            let mut params = vec![("method", "library.getArtists"), ("user", &user)];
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
