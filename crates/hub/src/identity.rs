// SPDX-FileCopyrightText: 2026 Dávid Sárosi
// SPDX-License-Identifier: AGPL-3.0-only

//! Who the hub is, and who its devices are: certificates it makes itself.

use rcgen::{
    BasicConstraints, CertificateParams, DnType, IsCa, Issuer, KeyPair, PKCS_ECDSA_P384_SHA384,
    PublicKeyData, SignatureAlgorithm,
};

/// The hub's own certificate. Devices know it by its fingerprint; it signs theirs.
pub struct Identity {
    certificate: String,
    key: String,
    fingerprint: [u8; 32],
}

/// A certificate and its private key, both PEM.
pub struct Signed {
    /// The certificate.
    pub certificate: String,
    /// The key: a secret.
    pub key: String,
}

fn named(name: &str) -> Result<CertificateParams, rcgen::Error> {
    let mut p = CertificateParams::new(vec![])?;
    p.distinguished_name.push(DnType::CommonName, name);
    Ok(p)
}

/// What the hub's certificate says; the same each time, so that it can sign
/// from its key alone.
fn hub() -> Result<CertificateParams, rcgen::Error> {
    let mut p = named("Nucleus Workbook hub")?;
    p.is_ca = IsCa::Ca(BasicConstraints::Constrained(0));
    Ok(p)
}

/// The public half of a device's key, as the device sent it: a point of P-384.
struct Public<'a>(&'a [u8]);

impl PublicKeyData for Public<'_> {
    fn der_bytes(&self) -> &[u8] {
        self.0
    }
    fn algorithm(&self) -> &'static SignatureAlgorithm {
        &PKCS_ECDSA_P384_SHA384
    }
}

impl Identity {
    /// A new one.
    pub fn new() -> Result<Self, rcgen::Error> {
        let key = KeyPair::generate()?;
        let certificate = hub()?.self_signed(&key)?;
        Ok(Self {
            certificate: certificate.pem(),
            key: key.serialize_pem(),
            fingerprint: nucleus_crypto::sha256(certificate.der()),
        })
    }

    /// The one made before, from its PEMs.
    pub fn read(certificate: &str, key: &str) -> Result<Self, String> {
        let der = pem::parse(certificate).map_err(|e| e.to_string())?;
        KeyPair::from_pem(key).map_err(|e| e.to_string())?;
        Ok(Self {
            certificate: certificate.into(),
            key: key.into(),
            fingerprint: nucleus_crypto::sha256(der.contents()),
        })
    }

    /// What an invitation carries, so that a device speaks to this hub alone.
    pub fn fingerprint(&self) -> [u8; 32] {
        self.fingerprint
    }

    /// The certificate and the key, PEM: to be kept where only the hub reads.
    pub fn pem(&self) -> (&str, &str) {
        (&self.certificate, &self.key)
    }

    /// A certificate for the device called `name`.
    pub fn sign(&self, name: &str) -> Result<Signed, rcgen::Error> {
        let issuer = Issuer::new(hub()?, KeyPair::from_pem(&self.key)?);
        let key = KeyPair::generate()?;
        let certificate = named(name)?.signed_by(&key, &issuer)?;
        Ok(Signed { certificate: certificate.pem(), key: key.serialize_pem() })
    }

    /// A certificate for the device called `name`, whose public key is `key`.
    /// That it has the private one it shows whenever it comes in.
    pub fn sign_key(&self, name: &str, key: &[u8]) -> Result<String, rcgen::Error> {
        // Uncompressed: 4, x, y.
        if key.len() != 97 || key[0] != 4 {
            return Err(rcgen::Error::CouldNotParseKeyPair);
        }
        let issuer = Issuer::new(hub()?, KeyPair::from_pem(&self.key)?);
        Ok(named(name)?.signed_by(&Public(key), &issuer)?.pem())
    }
}
