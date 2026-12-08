//! Loads normalized project records (JSON files) into Postgres, and keeps each original payload
//! in MinIO. Re-running is safe: projects are upserted by RERA number and their buildings and
//! inventory are replaced in one transaction.
//!
//!   ingester <dir-with-json> [--no-minio]
//! Env: DATABASE_URL (postgres://user:pass@host:port/db?sslmode=disable; Aiven needs TLS, see README)
//!      MINIO_ENDPOINT MINIO_ACCESS_KEY MINIO_SECRET_KEY MINIO_BUCKET MINIO_REGION
mod demo;
mod model;
mod s3;

use anyhow::{Context, Result};
use model::ProjectRecord;
use sha2::{Digest, Sha256};
use std::{env, fs, path::PathBuf};
use tokio_postgres::NoTls;

#[tokio::main]
async fn main() -> Result<()> {
    let mut args: Vec<String> = env::args().skip(1).collect();
    let no_minio = args.iter().any(|a| a == "--no-minio");
    args.retain(|a| a != "--no-minio");
    if args.first().map(String::as_str) == Some("gen-demo") {
        return gen_demo(&args[1..]).await;
    }
    let dir = PathBuf::from(args.first().context("usage: ingester <dir> [--no-minio] | gen-demo [--seed N]")?);

    let mut files: Vec<PathBuf> = fs::read_dir(&dir)?
        .filter_map(|e| e.ok().map(|e| e.path()))
        .filter(|p| p.extension().is_some_and(|x| x == "json"))
        .collect();
    files.sort();

    let url = env::var("DATABASE_URL").context("DATABASE_URL is not set")?;
    let (mut db, conn) = tokio_postgres::connect(&url, NoTls).await?;
    tokio::spawn(async move {
        if let Err(e) = conn.await {
            eprintln!("postgres connection error: {e}");
        }
    });

    let minio = if no_minio { None } else { Some(minio_from_env()?) };
    let http = reqwest::Client::new();

    let (mut ok, mut failed) = (0, 0);
    for f in files {
        let bytes = fs::read(&f)?;
        let result: Result<()> = async {
            let rec: ProjectRecord = serde_json::from_slice(&bytes).context("not a valid project record")?;
            rec.validate()?;
            let raw_key = format!("raw/{}/{}.json", rec.key(), &hex::encode(Sha256::digest(&bytes))[..16]);
            if let Some(m) = &minio {
                m.put(&http, &raw_key, bytes.clone()).await?;
            }
            upsert(&mut db, &rec, minio.as_ref().map(|_| raw_key.as_str())).await
        }
        .await;
        match result {
            Ok(()) => ok += 1,
            Err(e) => {
                failed += 1;
                eprintln!("FAILED {}: {e:#}", f.display());
            }
        }
    }
    println!("ingested {ok}, failed {failed}");
    if failed > 0 {
        std::process::exit(1);
    }
    Ok(())
}

async fn gen_demo(args: &[String]) -> Result<()> {
    let seed = match args.iter().position(|a| a == "--seed") {
        Some(i) => args.get(i + 1).context("--seed needs a number")?.parse::<u64>()?,
        None => 42,
    };
    let url = env::var("DATABASE_URL").context("DATABASE_URL is not set")?;
    let (mut db, conn) = tokio_postgres::connect(&url, NoTls).await?;
    tokio::spawn(async move {
        if let Err(e) = conn.await {
            eprintln!("postgres connection error: {e}");
        }
    });
    let today = chrono::Utc::now().date_naive();
    let (sales, listings) = demo::run(&mut db, seed, today).await?;
    println!("DEMO DATA: generated {sales} registered transactions and {listings} asking prices (seed {seed}); all rows flagged is_demo");
    Ok(())
}

fn minio_from_env() -> Result<s3::Minio> {
    let get = |k: &str| env::var(k).with_context(|| format!("{k} is not set (or pass --no-minio)"));
    Ok(s3::Minio {
        endpoint: get("MINIO_ENDPOINT")?,
        access_key: get("MINIO_ACCESS_KEY")?,
        secret_key: get("MINIO_SECRET_KEY")?,
        bucket: get("MINIO_BUCKET")?,
        region: env::var("MINIO_REGION").unwrap_or_else(|_| "us-east-1".into()),
    })
}

async fn upsert(db: &mut tokio_postgres::Client, r: &ProjectRecord, raw_key: Option<&str>) -> Result<()> {
    let tx = db.transaction().await?;
    let area: i64 = tx
        .query_one("INSERT INTO area(name) VALUES ($1) ON CONFLICT (name) DO UPDATE SET name = EXCLUDED.name RETURNING id", &[&r.area.trim()])
        .await?
        .get(0);
    let dev: i64 = tx
        .query_one("INSERT INTO developer(name) VALUES ($1) ON CONFLICT (name) DO UPDATE SET name = EXCLUDED.name RETURNING id", &[&r.developer.trim()])
        .await?
        .get(0);
    let project: i64 = tx
        .query_one(
            "INSERT INTO project(project_key,rera_number,name,developer_id,area_id,address,status,possession_date,source_url,raw_key,fetched_at)
             VALUES ($1,$2,$3,$4,$5,$6,$7,$8::text::date,$9,$10,now())
             ON CONFLICT (project_key) DO UPDATE SET rera_number=EXCLUDED.rera_number, name=EXCLUDED.name, developer_id=EXCLUDED.developer_id,
               area_id=EXCLUDED.area_id, address=EXCLUDED.address, status=EXCLUDED.status,
               possession_date=EXCLUDED.possession_date, source_url=EXCLUDED.source_url,
               raw_key=COALESCE(EXCLUDED.raw_key, project.raw_key), fetched_at=now()
             RETURNING id",
            &[&r.key(), &r.rera_number, &r.name, &dev, &area, &r.address, &r.status, &r.possession_date, &r.source_url, &raw_key],
        )
        .await?
        .get(0);
    tx.execute("DELETE FROM building WHERE project_id = $1", &[&project]).await?;
    for b in &r.buildings {
        let bid: i64 = tx
            .query_one("INSERT INTO building(project_id,name) VALUES ($1,$2) RETURNING id", &[&project, &b.name.trim()])
            .await?
            .get(0);
        for i in &b.inventory {
            tx.execute(
                "INSERT INTO inventory(building_id,unit_type,carpet_area_sqft,total_units,booked_units)
                 VALUES ($1,$2,$3::float8::numeric,$4,$5)",
                &[&bid, &i.unit_type, &i.carpet_area_sqft, &i.total_units, &i.booked_units],
            )
            .await?;
        }
    }
    tx.commit().await?;
    Ok(())
}
