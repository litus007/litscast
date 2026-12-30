//! Ordre `litscast remote-camera`: la màscara de càmera remota en primer pla.
//! El servidor viu a `litscast-remote-camera` perquè també el fa servir
//! l'aplicació d'escriptori.

use std::process::ExitCode;
use std::time::Duration;

use anyhow::Result;
use clap::Args;

#[derive(Args)]
pub struct RemoteCameraArgs {
    /// Adreça local on escolta el servidor de la màscara.
    #[arg(long, default_value = "127.0.0.1")]
    bind: String,
    /// Port local del servidor de la màscara.
    #[arg(long, default_value_t = 8787)]
    port: u16,
    /// Adreça pública HTTPS que surt als enllaços de l'invitat (per exemple
    /// un túnel HTTPS). Per defecte http://127.0.0.1:port, que només funciona
    /// en aquest ordinador.
    #[arg(long)]
    public_url: Option<String>,
    /// Servei OBS Ninja a fer servir per sota (per autoallotjar-lo, canvia'l).
    #[arg(long, default_value = "https://vdo.ninja")]
    vdo: String,
}

pub fn run(args: RemoteCameraArgs) -> Result<ExitCode> {
    let server =
        litscast_remote_camera::RemoteCameraServer::start(&args.bind, args.port, args.public_url.as_deref(), &args.vdo)?;
    println!("Màscara de càmera remota de Litscast");
    println!("Obre la configuració al navegador: {}", server.local_url());
    println!(
        "Per convidar una altra persona, passa --public-url https://... amb un túnel HTTPS: amb HTTP la càmera i el micròfon queden bloquejats."
    );
    println!(
        "Afegeix l'adreça de la vista com a font Navegador a Litscast (les pàgines ho recorden)."
    );
    println!("Prem Ctrl+C per aturar-la.");
    loop {
        std::thread::park_timeout(Duration::from_secs(3600));
    }
}
