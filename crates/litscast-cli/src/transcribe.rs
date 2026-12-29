use super::*;
use litscast_protocol::transcribe::{TranscribeStartParams, TranscribeStatus};

#[derive(clap::Subcommand)]
pub enum Command {
    /// Start a local speech-to-text helper, a separate program that reads
    /// the program mix (16 kHz mono s16le PCM) on stdin and writes one
    /// caption per line on stdout; each line is stored under a data key
    /// that `subtitle` sources show. Give the program and its arguments
    /// after `--`, for example:
    ///
    ///   litscast transcribe start -- whisper-caption --model ggml-base.bin
    ///
    /// Only runs while the live engine does; starting it is local only.
    Start {
        /// The data key each caption line is set to.
        #[arg(long, default_value = "subtitle")]
        key: String,
        #[arg(long, help = "Print JSON")]
        json: bool,
        /// The program and its arguments, after `--`.
        #[arg(last = true, required = true, num_args = 1.., value_name = "PROGRAM")]
        program: Vec<String>,
    },
    /// Stop the speech-to-text helper and clear its caption.
    Stop {
        #[arg(long, help = "Print JSON")]
        json: bool,
    },
    /// Show whether the helper runs, its captions and last error.
    Status {
        #[arg(long, help = "Print JSON")]
        json: bool,
    },
}

pub fn run(command: Command) -> Result<ExitCode> {
    match command {
        Command::Start { key, json, program } => {
            let Some(mut client) = Client::connect()? else {
                bail!("litscastd isn't running");
            };
            let mut program = program.into_iter();
            let Some(command) = program.next() else {
                bail!("give the speech-to-text program after `--`");
            };
            let params = TranscribeStartParams {
                command,
                args: program.collect(),
                key,
            };
            let status: TranscribeStatus = client.call(Method::TranscribeStart(Box::new(params)))?;
            print_status(&status, json)
        }
        Command::Stop { json } => {
            let Some(mut client) = Client::connect()? else {
                bail!("the transcriber isn't running: litscastd isn't running");
            };
            let status: TranscribeStatus = client.call(Method::TranscribeStop)?;
            print_status(&status, json)
        }
        Command::Status { json } => {
            let Some(mut client) = Client::connect()? else {
                if json {
                    println!("null");
                } else {
                    println!("Transcriber off: litscastd isn't running");
                }
                return Ok(ExitCode::SUCCESS);
            };
            let status: TranscribeStatus = client.call(Method::TranscribeStatus)?;
            print_status(&status, json)
        }
    }
}

fn print_status(status: &TranscribeStatus, json: bool) -> Result<ExitCode> {
    if json {
        println!("{}", serde_json::to_string_pretty(status)?);
        return Ok(ExitCode::SUCCESS);
    }
    if status.running {
        print!("Transcriber running");
        if let Some(pid) = status.pid {
            print!(" (pid {pid})");
        }
        print!(": {}", status.command.as_deref().unwrap_or(""));
        for arg in &status.args {
            print!(" {arg}");
        }
        println!();
    } else if status.command.is_some() {
        println!("Transcriber off");
    } else {
        println!("Transcriber off");
        return Ok(ExitCode::SUCCESS);
    }
    if let Some(key) = &status.key {
        println!(
            "  captions to `{key}`: {} received",
            status.captions
        );
    }
    if let Some(caption) = &status.last_caption {
        println!("  last caption: {caption}");
    }
    if let Some(error) = &status.last_error {
        println!("  last error: {error}");
    }
    Ok(ExitCode::SUCCESS)
}
