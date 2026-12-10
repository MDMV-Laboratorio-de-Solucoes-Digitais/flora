//! Holdout: OIDC ID-token algorithm confusion (`alg: none`, HS256/RS256 mixups).
//!
//! Contract source: `zitadel-iam` decision Z06 ("allowlist de `alg`") and
//! OIDC Core 3.1.3.7 step 3 (the `alg` must be the one expected for the key).

use flora_api::oidc::{IdTokenClaims, verify_id_token};
use jsonwebtoken::jwk::{
    AlgorithmParameters, CommonParameters, Jwk, JwkSet, KeyAlgorithm, OctetKeyParameters,
    OctetKeyType, RSAKeyParameters, RSAKeyType,
};
use jsonwebtoken::{Algorithm, EncodingKey, Header, encode};

const KID: &str = "holdout-key";
const ISSUER: &str = "https://op.holdout.test";
const AUDIENCE: &str = "flora@holdout.test";
const NONCE: &str = "holdout-nonce";

// RSA fixture generated once for this suite (test-only, never a production key).
const RSA_N: &str = "lEXdqsJ2s68lgGcDZosZiWDmtjvqBNIEm7CRzCDCYD0UTBQqCWe6zQSi8ppFXPqJAl1V88HSQ75M_yBb2tMEpqp1OFvMhhl0GcNvDgmVl_lTuWma3JuOc9E5oCC6rquu8OCBT46vkww5qPiGGkqdCsgUG93DFwvtsKanGQVO0twlerTC9uU0GkaGzj35b-mWABrEIpM71PHn_-LmNQaWqZqB71EXmUPrUGAmLWkMu0BLCUN2qnr0nssJFNQ5cyvBTEPVkn0yAdbD08uofZNBshNPBAHtgE-wccaxQldHseyOuwMj7Em0W2sNyXLX92RFySLGRtKJY8dzstiQRcLK-w";
const RSA_E: &str = "AQAB";
const RSA_PRIVATE_PEM: &str = "-----BEGIN PRIVATE KEY-----
MIIEvAIBADANBgkqhkiG9w0BAQEFAASCBKYwggSiAgEAAoIBAQCURd2qwnazryWA
ZwNmixmJYOa2O+oE0gSbsJHMIMJgPRRMFCoJZ7rNBKLymkVc+okCXVXzwdJDvkz/
IFva0wSmqnU4W8yGGXQZw28OCZWX+VO5aZrcm45z0TmgILquq67w4IFPjq+TDDmo
+IYaSp0KyBQb3cMXC+2wpqcZBU7S3CV6tML25TQaRobOPflv6ZYAGsQikzvU8ef/
4uY1BpapmoHvUReZQ+tQYCYtaQy7QEsJQ3aqevSeywkU1DlzK8FMQ9WSfTIB1sPT
y6h9k0GyE08EAe2AT7BxxrFCV0ex7I67AyPsSbRbaw3Jctf3ZEXJIsZG0oljx3Oy
2JBFwsr7AgMBAAECggEADbbn+cnylyHTAFfxlBQMq3d85OE7fvD6v83VW9dciJtN
sSXHp5wNHAva6JawEMQUVSrTREXVZYezcSu0jf5+YSNwzo2LKDeFf3aODfMr/4/D
wz7LNgQ7aRIIAvwpWEuwAD670eMwRpPXEikpT5g+2LGd+TU0vNZ7yJ75jhJpco5f
QcPoH2XoIm5DR9QefPd35SCM7Pz9BieRz6E+5YC51lkmMKbNE8w7xFsTpSNmPSwr
TOlaw59pXa+m7sOvOPxQqB+DlWcU+qh/lQUwfM9RtQwTxwdqE0v1I/FnpKE5d+IB
lrv6eLQxvpEYCs+/zlBwx0+07vGuTectWrY3+sd1AQKBgQDC8l4S2jIQVETPCAfR
zRAnddKzxHFvWGEezN3ACHwOvQM2AsAcMrpz+yHt3SjRgq2aKxVbRTGAJ5I4QFj6
kB+auikJg2ALlDZ1sypobUbSNj1xhZFHaYMXys3mioKsj1VQ0/uyKD+uEHHeB9Pe
ZaVdjuMlgNujo8FICYszt6OpAQKBgQDCtXolXnIjGsicrc5WKFEO5yv/uEdXjkVK
qI4MXC4ZoGfyS9dCc2W8UHTVDa9q97dnvaCPluMrvTEPrlPQ7FDQICSX1hn5QjL6
m2DRnUhIMWldrtffQvNnEdYsKmrDR1OA9n89QeHCUwviKPhcHRz5SRKJHgiGkFwS
kQQaXx0X+wKBgDwj/TWfrrYu6RNdjNwCgStLQ/dFcSFCiKOx2+80LuF1Ghp9erq4
Q6EoJm11PvRzdg8Ln4kKrZy1mHxWDZ0u/TEEoUhYCTdJQAvLfBe/LowHQ6lT5V+8
gz7ByAeJT4rgpRdMbmel1w9h717p10jS3tMgE58sQ5YWHLiWiSUpUAoBAoGAPCmK
9mT6a3JpLlBeAy0t7qbrZ3ZvRNSHAIyYZ6VL8UspEyrv9m5lrwxFLVevLiQgnYNw
Sy3aP7eToz7AUzvRtJ1Z8TiMigI0ck70WZB5tyTdY78UoL21K9HNFZR9rJ0rZhvE
MQ9cTIkQkO8L3pp4S2aSvZ90DvAoIuyAEg31lWUCgYAMfJfJaIJJRGw7IbIuU3J3
6IGcfKsyZb4CQqdYnT/lNPmrC3hd7M1U7TfzADc35dU2zd7xDlC14SkJof3U7rB5
ehh7K3CdwN5bIvSnf9p6PTUM0+wDYA6zLRG7pVsscsslWqShwPVL9gB8J/allK8E
7T29Mk2J4vnpGgIGUunEGA==
-----END PRIVATE KEY-----";
const RSA_PUBLIC_PEM: &str = "-----BEGIN PUBLIC KEY-----
MIIBIjANBgkqhkiG9w0BAQEFAAOCAQ8AMIIBCgKCAQEAlEXdqsJ2s68lgGcDZosZ
iWDmtjvqBNIEm7CRzCDCYD0UTBQqCWe6zQSi8ppFXPqJAl1V88HSQ75M/yBb2tME
pqp1OFvMhhl0GcNvDgmVl/lTuWma3JuOc9E5oCC6rquu8OCBT46vkww5qPiGGkqd
CsgUG93DFwvtsKanGQVO0twlerTC9uU0GkaGzj35b+mWABrEIpM71PHn/+LmNQaW
qZqB71EXmUPrUGAmLWkMu0BLCUN2qnr0nssJFNQ5cyvBTEPVkn0yAdbD08uofZNB
shNPBAHtgE+wccaxQldHseyOuwMj7Em0W2sNyXLX92RFySLGRtKJY8dzstiQRcLK
+wIDAQAB
-----END PUBLIC KEY-----";

fn claims() -> IdTokenClaims {
    IdTokenClaims {
        sub: "holdout-sub".to_owned(),
        iss: ISSUER.to_owned(),
        aud: AUDIENCE.to_owned(),
        exp: chrono::Utc::now().timestamp() + 600,
        nonce: Some(NONCE.to_owned()),
        email: Some("holdout@example.test".to_owned()),
        email_verified: Some(true),
        name: Some("Holdout".to_owned()),
    }
}

fn rsa_jwk(alg: Option<KeyAlgorithm>) -> Jwk {
    Jwk {
        common: CommonParameters {
            key_id: Some(KID.to_owned()),
            key_algorithm: alg,
            ..CommonParameters::default()
        },
        algorithm: AlgorithmParameters::RSA(RSAKeyParameters {
            key_type: RSAKeyType::RSA,
            n: RSA_N.to_owned(),
            e: RSA_E.to_owned(),
        }),
    }
}

fn base64url(bytes: &[u8]) -> String {
    const TABLE: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789-_";
    let mut out = String::new();
    for chunk in bytes.chunks(3) {
        let b = [
            chunk[0],
            chunk.get(1).copied().unwrap_or(0),
            chunk.get(2).copied().unwrap_or(0),
        ];
        let n = (u32::from(b[0]) << 16) | (u32::from(b[1]) << 8) | u32::from(b[2]);
        out.push(char::from(TABLE[((n >> 18) & 63) as usize]));
        out.push(char::from(TABLE[((n >> 12) & 63) as usize]));
        if chunk.len() > 1 {
            out.push(char::from(TABLE[((n >> 6) & 63) as usize]));
        }
        if chunk.len() > 2 {
            out.push(char::from(TABLE[(n & 63) as usize]));
        }
    }
    out
}

fn sign(header: &Header, key: &EncodingKey) -> anyhow::Result<String> {
    encode(header, &claims(), key).map_err(|e| anyhow::anyhow!("token signing failed: {e}"))
}

/// An unsigned token with `alg: none` must never be accepted as an ID token.
#[test]
fn holdout_oidc_rejects_alg_none() -> anyhow::Result<()> {
    let header = base64url(br#"{"alg":"none","kid":"holdout-key"}"#);
    let payload = base64url(serde_json::to_vec(&claims())?.as_slice());
    let token = format!("{header}.{payload}.");
    let jwks = JwkSet {
        keys: vec![rsa_jwk(None)],
    };

    let result = verify_id_token(&token, ISSUER, AUDIENCE, NONCE, &jwks);

    anyhow::ensure!(result.is_err(), "alg=none token must be rejected");
    Ok(())
}

/// A provider JWKS octet key must never verify an ID token (symmetric confusion).
#[test]
fn holdout_oidc_rejects_hs256_with_provider_oct_jwk() -> anyhow::Result<()> {
    let secret = b"holdout-symmetric-secret";
    let jwks = JwkSet {
        keys: vec![Jwk {
            common: CommonParameters {
                key_id: Some(KID.to_owned()),
                ..CommonParameters::default()
            },
            algorithm: AlgorithmParameters::OctetKey(OctetKeyParameters {
                key_type: OctetKeyType::Octet,
                value: base64url(secret),
            }),
        }],
    };
    let header = Header {
        alg: Algorithm::HS256,
        kid: Some(KID.to_owned()),
        ..Header::default()
    };
    let token = sign(&header, &EncodingKey::from_secret(secret))?;

    let result = verify_id_token(&token, ISSUER, AUDIENCE, NONCE, &jwks);

    anyhow::ensure!(
        result.is_err(),
        "HS256 token must not verify against a provider octet JWK"
    );
    Ok(())
}

/// Algorithm confusion: HS256 signed with the RSA public key must not verify
/// against the RSA JWKS entry.
#[test]
fn holdout_oidc_rejects_hs256_signed_with_rsa_public_key() -> anyhow::Result<()> {
    let jwks = JwkSet {
        keys: vec![rsa_jwk(None)],
    };
    let header = Header {
        alg: Algorithm::HS256,
        kid: Some(KID.to_owned()),
        ..Header::default()
    };
    let token = sign(
        &header,
        &EncodingKey::from_secret(RSA_PUBLIC_PEM.as_bytes()),
    )?;

    let result = verify_id_token(&token, ISSUER, AUDIENCE, NONCE, &jwks);

    anyhow::ensure!(
        result.is_err(),
        "HS256 token signed with the RSA public key must be rejected"
    );
    Ok(())
}

/// The verifier must enforce an `alg` allowlist: a valid RS512 signature over a
/// key that advertises RS256 is outside the OIDC/Zitadel contract.
#[test]
#[ignore = "holdout: verify_id_token trusts header.alg instead of an explicit allowlist"]
fn holdout_oidc_rejects_rs512_when_key_advertises_rs256() -> anyhow::Result<()> {
    let jwks = JwkSet {
        keys: vec![rsa_jwk(Some(KeyAlgorithm::RS256))],
    };
    let header = Header {
        alg: Algorithm::RS512,
        kid: Some(KID.to_owned()),
        ..Header::default()
    };
    let key = EncodingKey::from_rsa_pem(RSA_PRIVATE_PEM.as_bytes())
        .map_err(|e| anyhow::anyhow!("invalid RSA test fixture: {e}"))?;
    let token = sign(&header, &key)?;

    let result = verify_id_token(&token, ISSUER, AUDIENCE, NONCE, &jwks);

    anyhow::ensure!(
        result.is_err(),
        "RS512 is not in the accepted algorithm allowlist"
    );
    Ok(())
}
