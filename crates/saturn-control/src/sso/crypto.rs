// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (c) 2025-2026 zvirox and the Easy Edits Pro authors
// Also available under the EEP commercial licence — see LICENSING.md
//! Shared RSA signature and IdP key parsing helpers for OIDC and SAML.

use base64::engine::general_purpose::{STANDARD, URL_SAFE_NO_PAD};
use base64::Engine as _;
use rsa::pkcs1v15::Pkcs1v15Sign;
use rsa::pkcs8::DecodePublicKey;
use rsa::traits::PublicKeyParts;
use rsa::{BigUint, RsaPublicKey};
use sha2::{Digest, Sha256, Sha384, Sha512};

#[derive(Clone, Copy, Debug)]
pub(crate) enum RsaDigest {
    Sha256,
    Sha384,
    Sha512,
}

impl RsaDigest {
    pub(crate) fn for_jwt_alg(alg: &str) -> Option<Self> {
        match alg {
            "RS256" => Some(Self::Sha256),
            "RS384" => Some(Self::Sha384),
            "RS512" => Some(Self::Sha512),
            _ => None,
        }
    }

    pub(crate) fn for_xml_signature(uri: &str) -> Option<Self> {
        match uri {
            "http://www.w3.org/2001/04/xmldsig-more#rsa-sha256" => Some(Self::Sha256),
            "http://www.w3.org/2001/04/xmldsig-more#rsa-sha384" => Some(Self::Sha384),
            "http://www.w3.org/2001/04/xmldsig-more#rsa-sha512" => Some(Self::Sha512),
            _ => None,
        }
    }

    pub(crate) fn for_xml_digest(uri: &str) -> Option<Self> {
        match uri {
            "http://www.w3.org/2001/04/xmlenc#sha256" => Some(Self::Sha256),
            "http://www.w3.org/2001/04/xmldsig-more#sha384"
            | "http://www.w3.org/2001/04/xmlenc#sha384" => Some(Self::Sha384),
            "http://www.w3.org/2001/04/xmlenc#sha512" => Some(Self::Sha512),
            _ => None,
        }
    }

    pub(crate) fn digest(self, bytes: &[u8]) -> Vec<u8> {
        match self {
            Self::Sha256 => Sha256::digest(bytes).to_vec(),
            Self::Sha384 => Sha384::digest(bytes).to_vec(),
            Self::Sha512 => Sha512::digest(bytes).to_vec(),
        }
    }

    pub(crate) fn verify(self, key: &RsaPublicKey, message: &[u8], signature: &[u8]) -> bool {
        let digest = self.digest(message);
        let scheme = match self {
            Self::Sha256 => Pkcs1v15Sign::new::<Sha256>(),
            Self::Sha384 => Pkcs1v15Sign::new::<Sha384>(),
            Self::Sha512 => Pkcs1v15Sign::new::<Sha512>(),
        };
        key.verify(scheme, &digest, signature).is_ok()
    }

    pub(crate) fn sign(self, key: &rsa::RsaPrivateKey, message: &[u8]) -> Result<Vec<u8>, String> {
        let digest = self.digest(message);
        let scheme = match self {
            Self::Sha256 => Pkcs1v15Sign::new::<Sha256>(),
            Self::Sha384 => Pkcs1v15Sign::new::<Sha384>(),
            Self::Sha512 => Pkcs1v15Sign::new::<Sha512>(),
        };
        key.sign(scheme, &digest).map_err(|error| error.to_string())
    }
}

/// Build an RSA public key from a JWK's base64url `n` and `e` values.
pub(crate) fn rsa_public_key_from_jwk(n: &str, e: &str) -> Result<RsaPublicKey, String> {
    let n_bytes = URL_SAFE_NO_PAD
        .decode(n)
        .map_err(|error| format!("invalid JWK modulus: {error}"))?;
    let e_bytes = URL_SAFE_NO_PAD
        .decode(e)
        .map_err(|error| format!("invalid JWK exponent: {error}"))?;
    RsaPublicKey::new(
        BigUint::from_bytes_be(&n_bytes),
        BigUint::from_bytes_be(&e_bytes),
    )
    .map_err(|error| format!("invalid JWK RSA key: {error}"))
}

/// Parse a PEM or base64 DER X.509 certificate and extract its RSA public key.
pub(crate) fn rsa_public_key_from_certificate(certificate: &str) -> Result<RsaPublicKey, String> {
    let der = decode_certificate_der(certificate)?;
    let spki = extract_spki(&der)?;
    RsaPublicKey::from_public_key_der(spki)
        .map_err(|error| format!("invalid IdP certificate public key: {error}"))
}

pub(crate) fn encode_jwk_component(bytes: &[u8]) -> String {
    URL_SAFE_NO_PAD.encode(bytes)
}

pub(crate) fn public_key_jwk(key: &RsaPublicKey) -> (String, String) {
    (
        encode_jwk_component(&key.n().to_bytes_be()),
        encode_jwk_component(&key.e().to_bytes_be()),
    )
}

fn decode_certificate_der(certificate: &str) -> Result<Vec<u8>, String> {
    let trimmed = certificate.trim();
    let body = if trimmed.contains("-----BEGIN CERTIFICATE-----") {
        trimmed
            .lines()
            .filter(|line| !line.trim().starts_with("-----"))
            .collect::<String>()
    } else {
        trimmed.chars().filter(|c| !c.is_whitespace()).collect()
    };
    STANDARD
        .decode(body)
        .map_err(|error| format!("invalid IdP certificate base64: {error}"))
}

struct DerReader<'a> {
    data: &'a [u8],
    pos: usize,
}

impl<'a> DerReader<'a> {
    fn new(data: &'a [u8]) -> Self {
        Self { data, pos: 0 }
    }

    /// Returns `(tag, value, start, end)` where `start`/`end` cover the full TLV.
    fn next(&mut self) -> Result<(u8, &'a [u8], usize, usize), String> {
        let start = self.pos;
        let tag = *self
            .data
            .get(self.pos)
            .ok_or_else(|| "truncated DER tag".to_string())?;
        self.pos += 1;
        let first_len = *self
            .data
            .get(self.pos)
            .ok_or_else(|| "truncated DER length".to_string())?;
        self.pos += 1;
        let len = if first_len & 0x80 == 0 {
            first_len as usize
        } else {
            let count = (first_len & 0x7f) as usize;
            if count == 0 || count > 4 {
                return Err("unsupported DER length".to_string());
            }
            let mut len = 0usize;
            for _ in 0..count {
                let byte = *self
                    .data
                    .get(self.pos)
                    .ok_or_else(|| "truncated DER length".to_string())?;
                self.pos += 1;
                len = (len << 8) | byte as usize;
            }
            len
        };
        let value_start = self.pos;
        let end = value_start
            .checked_add(len)
            .filter(|&end| end <= self.data.len())
            .ok_or_else(|| "truncated DER value".to_string())?;
        self.pos = end;
        Ok((tag, &self.data[value_start..end], start, end))
    }
}

fn extract_spki(der: &[u8]) -> Result<&[u8], String> {
    let mut outer = DerReader::new(der);
    let (tag, cert_body, _, _) = outer.next()?;
    if tag != 0x30 {
        return Err("certificate is not a DER sequence".to_string());
    }
    let mut cert = DerReader::new(cert_body);
    let (tbs_tag, tbs_body, _, _) = cert.next()?;
    if tbs_tag != 0x30 {
        return Err("certificate tbsCertificate is not a sequence".to_string());
    }
    let mut tbs = DerReader::new(tbs_body);
    let mut element = tbs.next()?;
    if element.0 == 0xA0 {
        element = tbs.next()?;
    }
    // Skip serialNumber, signature, issuer, validity and subject.
    for _ in 1..5 {
        element = tbs.next()?;
    }
    if element.0 == 0x00 {
        return Err("certificate missing subjectPublicKeyInfo".to_string());
    }
    let (spki_tag, _, spki_start, spki_end) = tbs.next()?;
    if spki_tag != 0x30 {
        return Err("certificate subjectPublicKeyInfo is not a sequence".to_string());
    }
    Ok(&tbs_body[spki_start..spki_end])
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::sso::test_support::{test_idp_certificate, test_public_key, test_jwks};

    #[test]
    fn cert_parses_to_the_configured_test_key() {
        let key = rsa_public_key_from_certificate(&test_idp_certificate()).unwrap();
        assert_eq!(key, test_public_key());
    }

    #[test]
    fn malformed_certificate_is_rejected() {
        assert!(rsa_public_key_from_certificate("not a certificate").is_err());
        assert!(rsa_public_key_from_certificate("AAAA").is_err());
    }

    #[test]
    fn jwk_parses_to_the_test_key() {
        let jwks = test_jwks();
        let key = &jwks["keys"][0];
        let parsed = rsa_public_key_from_jwk(key["n"].as_str().unwrap(), key["e"].as_str().unwrap())
            .unwrap();
        assert_eq!(parsed, test_public_key());
    }
}
