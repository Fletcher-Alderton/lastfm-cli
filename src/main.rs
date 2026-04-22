mod auth;
mod client;
mod commands;

use clap::{Parser, Subcommand};

#[derive(Parser)]
#[command(name = "lastfm-cli", version, about = "A CLI for the Last.fm API")]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    /// Configure API key and secret
    Config {
        /// Your Last.fm API key
        #[arg(long)]
        api_key: String,
        /// Your Last.fm API shared secret
        #[arg(long)]
        api_secret: String,
    },
    /// Authenticate with Last.fm (desktop browser flow)
    Login,
    /// Authenticate with Last.fm (username/password flow)
    LoginMobile {
        #[arg(long)]
        username: String,
    },
    /// Show current auth status
    Status,
    /// Log out (remove saved session)
    Logout,
    /// Album commands
    #[command(subcommand)]
    Album(commands::album::AlbumCommands),
    /// Artist commands
    #[command(subcommand)]
    Artist(commands::artist::ArtistCommands),
    /// Chart commands
    #[command(subcommand)]
    Chart(commands::chart::ChartCommands),
    /// Geo commands
    #[command(subcommand)]
    Geo(commands::geo::GeoCommands),
    /// Library commands
    #[command(subcommand)]
    Library(commands::library::LibraryCommands),
    /// Tag commands
    #[command(subcommand)]
    Tag(commands::tag::TagCommands),
    /// Track commands
    #[command(subcommand)]
    Track(commands::track::TrackCommands),
    /// User commands
    #[command(subcommand)]
    User(commands::user::UserCommands),
}

#[tokio::main]
async fn main() -> client::Result<()> {
    let cli = Cli::parse();

    match cli.command {
        Commands::Config {
            api_key,
            api_secret,
        } => {
            let mut config = auth::Config::load()?.unwrap_or(auth::Config {
                api_key: String::new(),
                api_secret: String::new(),
                session_key: None,
                username: None,
            });
            config.api_key = api_key;
            config.api_secret = api_secret;
            config.save()?;
            println!("Configuration saved.");
        }
        Commands::Login => {
            let config = require_config()?;
            let c = client::LastFmClient::new(config.api_key.clone(), config.api_secret.clone())?;
            let (sk, username) = auth::login_desktop(&c).await?;
            let mut config = config;
            config.session_key = Some(sk);
            config.username = Some(username.clone());
            config.save()?;
            println!("Logged in as {username}. Session saved.");
        }
        Commands::LoginMobile { username } => {
            let config = require_config()?;
            let password = rpassword::prompt_password("Password: ")?;
            let c = client::LastFmClient::new(config.api_key.clone(), config.api_secret.clone())?;
            let (sk, username) = auth::login_mobile(&c, &username, &password).await?;
            let mut config = config;
            config.session_key = Some(sk);
            config.username = Some(username.clone());
            config.save()?;
            println!("Logged in as {username}. Session saved.");
        }
        Commands::Status => match auth::Config::load()? {
            Some(config) => {
                println!(
                    "API key: {}...",
                    &config.api_key[..8.min(config.api_key.len())]
                );
                match &config.username {
                    Some(u) => println!("Logged in as: {u}"),
                    None => println!("Not logged in."),
                }
            }
            None => println!("Not configured. Run `lastfm-cli config` first."),
        },
        Commands::Logout => match auth::Config::load()? {
            Some(mut config) => {
                config.session_key = None;
                config.username = None;
                config.save()?;
                println!("Logged out.");
            }
            None => println!("Not configured."),
        },
        Commands::Album(cmd) => {
            let c = build_client()?;
            commands::album::handle(&c, cmd).await?;
        }
        Commands::Artist(cmd) => {
            let c = build_client()?;
            commands::artist::handle(&c, cmd).await?;
        }
        Commands::Chart(cmd) => {
            let c = build_client()?;
            commands::chart::handle(&c, cmd).await?;
        }
        Commands::Geo(cmd) => {
            let c = build_client()?;
            commands::geo::handle(&c, cmd).await?;
        }
        Commands::Library(cmd) => {
            let c = build_client()?;
            commands::library::handle(&c, cmd).await?;
        }
        Commands::Tag(cmd) => {
            let c = build_client()?;
            commands::tag::handle(&c, cmd).await?;
        }
        Commands::Track(cmd) => {
            let c = build_client()?;
            commands::track::handle(&c, cmd).await?;
        }
        Commands::User(cmd) => {
            let c = build_client()?;
            commands::user::handle(&c, cmd).await?;
        }
    }

    Ok(())
}

fn require_config() -> client::Result<auth::Config> {
    auth::Config::load()?.ok_or_else(|| {
        "Not configured. Run `lastfm-cli config --api-key KEY --api-secret SECRET` first.".into()
    })
}

fn build_client() -> client::Result<client::LastFmClient> {
    let config = require_config()?;
    let mut c = client::LastFmClient::new(config.api_key, config.api_secret)?;
    if let Some(sk) = config.session_key {
        c = c.with_session(sk);
    }
    Ok(c)
}
