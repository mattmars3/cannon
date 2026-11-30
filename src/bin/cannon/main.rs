use clap::Parser;
use reqwest::Url;
use std::{error::Error, process::exit, time::Duration};
use tokio_util::io::ReaderStream;

use crate::options::OptionsError;

mod options;

#[tokio::main]
async fn main() -> Result<(), Box<dyn Error>> {
    let args = options::CommandLineArgs::parse();

    let options = match options::Options::with_args(args) {
        Ok(options) => options,
        Err(OptionsError::NoServerSpecified) => {
            eprintln!("No server specified as env var or command-line argument.");
            exit(1);
        }
        Err(OptionsError::NoApiKeySpecified) => {
            eprintln!(
                "No API key specified, you must provide one with an env var or command-line argument to authenticate uploads"
            );
            exit(1);
        }
        Err(OptionsError::InvalidUploadPath) => {
            eprintln!("Invalid file upload path specified. Check that the path exists.");
            exit(1);
        }
        Err(OptionsError::OsError(e)) => {
            eprintln!("OS Error: {e}");
            exit(1);
        }
    };

    let file = tokio::fs::File::open(&options.upload_file_path).await?;
    let body = reqwest::Body::wrap_stream(ReaderStream::new(file));

    let client = reqwest::Client::builder()
        .connect_timeout(Duration::from_secs(10))
        .build()?;

    let response = client
        .put(&options.server)
        .bearer_auth(&options.api_key)
        .query(&[("filename", &options.upload_file_name)])
        .header("Content-Type", "application/octet-stream")
        .body(body)
        .send()
        .await?;

    let status = response.status();
    let response_body = response.text().await?;

    if !status.is_success() {
        return Err(format!("Upload failed ({status}): {response_body}").into());
    }

    let url = Url::parse(options.server.as_str())?.join(&response_body)?;
    println!("{url}");
    Ok(())
}
