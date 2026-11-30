use clap::Parser;
use std::path::PathBuf;

const SERVER_ENV_VARNAME: &'static str = "CANNON_SERVER_URL";
const API_KEY_ENV_VARNAME: &'static str = "CANNON_API_KEY";

pub enum OptionsError {
    NoServerSpecified,
    NoApiKeySpecified,
    InvalidUploadPath,
    OsError(String),
}

// command line args passed in. Will overwrite any config values
#[derive(Parser, Debug)]
#[command(version, about)]
pub struct CommandLineArgs {
    upload_file_path: PathBuf,

    #[arg(short, long)]
    server: Option<String>,

    #[arg(short, long)]
    api_key: Option<String>,
}

pub struct Options {
    pub upload_file_path: PathBuf,
    pub upload_file_name: String,
    pub server: String,
    pub api_key: String,
}

impl Options {
    /// Check environment variables, but prefer command-line arguments if provided
    pub fn with_args(args: CommandLineArgs) -> Result<Self, OptionsError> {
        if !args.upload_file_path.exists() {
            return Err(OptionsError::InvalidUploadPath);
        }

        let file_name = match args.upload_file_path.file_name() {
            Some(file_name) => file_name,
            None => {
                return Err(OptionsError::OsError(
                    "Invalid path: ends in ...".to_string(),
                ));
            }
        };

        let file_name = file_name.to_string_lossy().to_string();

        let server = match args.server {
            Some(server) => server,
            None => {
                let server_env = std::env::var(SERVER_ENV_VARNAME)
                    .map_err(|_| OptionsError::NoServerSpecified)?;
                server_env
            }
        };

        let api_key = match args.api_key {
            Some(api_key) => api_key,
            None => {
                let api_key_env = std::env::var(API_KEY_ENV_VARNAME)
                    .map_err(|_| OptionsError::NoApiKeySpecified)?;
                api_key_env
            }
        };

        Ok(Self {
            upload_file_path: args.upload_file_path,
            upload_file_name: file_name,
            server,
            api_key,
        })
    }
}
