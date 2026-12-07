//! Minimal AWS SigV4 PUT for MinIO / S3 (path-style), stdlib-ish: hmac + sha2 + reqwest.
use anyhow::{bail, Result};
use hmac::{Hmac, Mac};
use sha2::{Digest, Sha256};

type HmacSha256 = Hmac<Sha256>;

pub struct Minio {
    pub endpoint: String, // e.g. http://localhost:9000
    pub access_key: String,
    pub secret_key: String,
    pub bucket: String,
    pub region: String,
}

fn hmac(key: &[u8], data: &str) -> Vec<u8> {
    let mut m = HmacSha256::new_from_slice(key).expect("hmac accepts any key length");
    m.update(data.as_bytes());
    m.finalize().into_bytes().to_vec()
}

pub fn signing_key(secret: &str, date: &str, region: &str, service: &str) -> Vec<u8> {
    let k = hmac(format!("AWS4{secret}").as_bytes(), date);
    let k = hmac(&k, region);
    let k = hmac(&k, service);
    hmac(&k, "aws4_request")
}

impl Minio {
    /// Builds the headers for `PUT /bucket/key`; split out so it can be tested without a network.
    pub fn put_headers(&self, key: &str, body: &[u8], amz_date: &str) -> Vec<(String, String)> {
        let date = &amz_date[..8];
        let host = self.endpoint.split("://").nth(1).unwrap_or(&self.endpoint).to_string();
        let payload_hash = hex::encode(Sha256::digest(body));
        let path = format!("/{}/{}", self.bucket, key);
        let canonical = format!(
            "PUT\n{path}\n\nhost:{host}\nx-amz-content-sha256:{payload_hash}\nx-amz-date:{amz_date}\n\nhost;x-amz-content-sha256;x-amz-date\n{payload_hash}"
        );
        let scope = format!("{date}/{}/s3/aws4_request", self.region);
        let to_sign = format!(
            "AWS4-HMAC-SHA256\n{amz_date}\n{scope}\n{}",
            hex::encode(Sha256::digest(canonical.as_bytes()))
        );
        let sig = hex::encode(hmac(&signing_key(&self.secret_key, date, &self.region, "s3"), &to_sign));
        let auth = format!(
            "AWS4-HMAC-SHA256 Credential={}/{scope}, SignedHeaders=host;x-amz-content-sha256;x-amz-date, Signature={sig}",
            self.access_key
        );
        vec![
            ("x-amz-date".into(), amz_date.into()),
            ("x-amz-content-sha256".into(), payload_hash),
            ("authorization".into(), auth),
        ]
    }

    pub async fn put(&self, client: &reqwest::Client, key: &str, body: Vec<u8>) -> Result<()> {
        let amz_date = chrono::Utc::now().format("%Y%m%dT%H%M%SZ").to_string();
        let mut req = client.put(format!("{}/{}/{}", self.endpoint, self.bucket, key));
        for (k, v) in self.put_headers(key, &body, &amz_date) {
            req = req.header(k, v);
        }
        let resp = req.body(body).send().await?;
        if !resp.status().is_success() {
            bail!("MinIO PUT {key} failed: {}", resp.status());
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn signing_key_matches_aws_documented_vector() {
        // From the AWS SigV4 documentation (iam, us-east-1, 20150830).
        let k = signing_key("wJalrXUtnFEMI/K7MDENG+bPxRfiCYEXAMPLEKEY", "20150830", "us-east-1", "iam");
        assert_eq!(hex::encode(k), "c4afb1cc5771d871763a393e44b703571b55cc28424d1a5e86da6ed3c154a4b9");
    }

    #[test]
    fn put_headers_are_deterministic_and_scoped() {
        let m = Minio { endpoint: "http://localhost:9000".into(), access_key: "AK".into(), secret_key: "SK".into(), bucket: "b".into(), region: "us-east-1".into() };
        let a = m.put_headers("raw/x.json", b"{}", "20261206T100000Z");
        let b = m.put_headers("raw/x.json", b"{}", "20261206T100000Z");
        assert_eq!(a, b);
        let auth = &a.iter().find(|(k, _)| k == "authorization").unwrap().1;
        assert!(auth.contains("Credential=AK/20261206/us-east-1/s3/aws4_request"));
    }
}
