//! Postgres connection with optional TLS. TLS is used whenever the URL asks for it
//! (`?sslmode=require`, which is what Aiven gives you). The server certificate is verified against
//! the CA file named by PGSSLROOTCERT (download "CA certificate" from the Aiven console), or, if
//! that is not set, against the standard public roots.
use anyhow::{Context, Result};
use std::{env, fs, io::BufReader};
use tokio_postgres::{config::SslMode, Client, Config, NoTls};

pub async fn connect(url: &str) -> Result<Client> {
    let cfg: Config = url.parse().context("DATABASE_URL is not a valid Postgres URL")?;
    if cfg.get_ssl_mode() == SslMode::Disable {
        let (client, conn) = cfg.connect(NoTls).await?;
        tokio::spawn(async move {
            if let Err(e) = conn.await {
                eprintln!("postgres connection error: {e}");
            }
        });
        return Ok(client);
    }
    let tls = tokio_postgres_rustls::MakeRustlsConnect::new(tls_config()?);
    let (client, conn) = cfg.connect(tls).await?;
    tokio::spawn(async move {
        if let Err(e) = conn.await {
            eprintln!("postgres connection error: {e}");
        }
    });
    Ok(client)
}

fn tls_config() -> Result<rustls::ClientConfig> {
    let mut roots = rustls::RootCertStore::empty();
    match env::var("PGSSLROOTCERT") {
        Ok(path) => {
            let pem = fs::read(&path).with_context(|| format!("cannot read PGSSLROOTCERT file {path}"))?;
            let mut n = 0;
            for cert in rustls_pemfile::certs(&mut BufReader::new(pem.as_slice())) {
                roots.add(cert?)?;
                n += 1;
            }
            anyhow::ensure!(n > 0, "no certificates found in {path}");
        }
        Err(_) => roots.extend(webpki_roots::TLS_SERVER_ROOTS.iter().cloned()),
    }
    #[allow(deprecated)]
    let provider = std::sync::Arc::new(rustls::crypto::ring::default_provider());
    Ok(rustls::ClientConfig::builder_with_provider(provider)
        .with_safe_default_protocol_versions()?
        .with_root_certificates(roots)
        .with_no_client_auth())
}
