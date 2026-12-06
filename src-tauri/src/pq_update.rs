//! Couche post-quantique de la mise à jour (modèle commun, copié dans chaque appli Tauri).
//!
//! Le plugin Tauri vérifie l'installeur avec minisign (Ed25519). On ajoute une SECONDE signature, ML-DSA-65 (FIPS 204) :
//! `latest.json` porte un champ `pq_signature` = signature ML-DSA du message canonique ci-dessous (version, et pour chaque
//! plateforme : url + signature minisign de l'installeur). Une mise à jour n'est acceptée que si les DEUX tiennent : un
//! ordinateur quantique qui casserait Ed25519 ne peut pas forger de mise à jour (il changerait la signature minisign du
//! manifeste, donc invaliderait la signature ML-DSA). Signature faite en CI (scripts/sign-update-pq.mjs).
use base64::Engine;
use fips204::ml_dsa_65;
use fips204::traits::{SerDes, Verifier};
use serde_json::Value;

/// Clé publique ML-DSA-65 de cette appli (base64). La clé privée est le secret CI `UPDATE_SIGNING_KEY_PQ`.
const PUBLIC_KEY_B64: &str = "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";
/// Séparation de domaine : une signature d'une autre appli ou d'un autre usage ne passe pas.
const DOMAIN: &str = "forge update pq1|universalconverter\n";

/// Message canonique signé : identique à scripts/sign-update-pq.mjs.
pub fn canonical_message(manifest: &Value) -> Option<String> {
    let version = manifest.get("version")?.as_str()?;
    let mut lines: Vec<String> = Vec::new();
    for (platform, entry) in manifest.get("platforms")?.as_object()? {
        lines.push(format!("{platform}|{}|{}", entry.get("url")?.as_str()?, entry.get("signature")?.as_str()?));
    }
    if lines.is_empty() {
        return None;
    }
    lines.sort();
    Some(format!("{DOMAIN}version:{version}\n{}\n", lines.join("\n")))
}

fn verify_with(public_key_b64: &str, message: &[u8], signature_b64: &str) -> Result<(), String> {
    let b64 = base64::engine::general_purpose::STANDARD;
    let pk_bytes: [u8; ml_dsa_65::PK_LEN] = b64
        .decode(public_key_b64.trim())
        .map_err(|_| "clé publique post-quantique illisible".to_string())?
        .try_into()
        .map_err(|_| "clé publique post-quantique de mauvaise taille".to_string())?;
    let sig: [u8; ml_dsa_65::SIG_LEN] = b64
        .decode(signature_b64.trim())
        .map_err(|_| "signature post-quantique illisible".to_string())?
        .try_into()
        .map_err(|_| "signature post-quantique de mauvaise taille".to_string())?;
    let pk = ml_dsa_65::PublicKey::try_from_bytes(pk_bytes).map_err(|_| "clé publique post-quantique invalide".to_string())?;
    if pk.verify(message, &sig, &[]) { Ok(()) } else { Err("signature post-quantique invalide".to_string()) }
}

/// Vérifie le manifeste de mise à jour (tel que le plugin l'a reçu : `update.rawJson`) avec la clé embarquée.
pub fn verify_manifest(manifest: &Value) -> Result<(), String> {
    verify_manifest_with(PUBLIC_KEY_B64, manifest)
}

fn verify_manifest_with(public_key_b64: &str, manifest: &Value) -> Result<(), String> {
    let sig = manifest.get("pq_signature").and_then(Value::as_str).ok_or("signature post-quantique absente : mise à jour refusée")?;
    let message = canonical_message(manifest).ok_or("manifeste de mise à jour incomplet")?;
    verify_with(public_key_b64, message.as_bytes(), sig)
}

/// Vérifie un fichier isolé (ex. exe portable) : la signature couvre `DOMAIN + nom + SHA-256` (hex minuscule).
#[allow(dead_code)] // utilisée seulement par les applis qui ont un exécutable portable
pub fn verify_file(name: &str, sha256_hex: &str, signature_b64: &str) -> Result<(), String> {
    let message = format!("{DOMAIN}file:{name}\nsha256:{}\n", sha256_hex.to_ascii_lowercase());
    verify_with(PUBLIC_KEY_B64, message.as_bytes(), signature_b64)
}

/// Commande Tauri : à appeler depuis le front AVANT de proposer ou de télécharger la mise à jour.
#[tauri::command]
pub fn update_verify_pq(raw: Value) -> Result<(), String> {
    verify_manifest(&raw)
}

#[cfg(test)]
mod tests {
    use super::*;
    use fips204::traits::Signer;
    use serde_json::json;

    fn signed(manifest: &mut Value) -> String {
        let (pk, sk) = ml_dsa_65::try_keygen().unwrap();
        let msg = canonical_message(manifest).unwrap();
        let sig = sk.try_sign(msg.as_bytes(), &[]).unwrap();
        let b64 = base64::engine::general_purpose::STANDARD;
        manifest["pq_signature"] = json!(b64.encode(sig));
        b64.encode(pk.into_bytes())
    }

    fn sample() -> Value {
        json!({ "version": "1.2.3", "notes": "x", "platforms": {
            "windows-x86_64": { "url": "https://example.test/a.exe", "signature": "SIGA" },
            "linux-x86_64": { "url": "https://example.test/a.AppImage", "signature": "SIGB" } } })
    }

    #[test]
    fn accepts_a_signed_manifest_and_ignores_extra_fields() {
        let mut m = sample();
        let pk = signed(&mut m);
        m["notes"] = json!("changed notes are not covered");
        assert!(verify_manifest_with(&pk, &m).is_ok());
    }

    #[test]
    fn refuses_tampering() {
        let mut m = sample();
        let pk = signed(&mut m);
        for edit in [
            |v: &mut Value| v["version"] = json!("9.9.9"),
            |v: &mut Value| v["platforms"]["windows-x86_64"]["url"] = json!("https://evil.test/a.exe"),
            |v: &mut Value| v["platforms"]["windows-x86_64"]["signature"] = json!("EVIL"),
            |v: &mut Value| { v["platforms"]["mac"] = json!({"url": "u", "signature": "s"}); },
        ] {
            let mut t = m.clone();
            edit(&mut t);
            assert!(verify_manifest_with(&pk, &t).is_err());
        }
    }

    #[test]
    fn refuses_missing_wrong_or_garbage_signature() {
        let mut m = sample();
        let pk = signed(&mut m);
        let mut none = m.clone();
        none.as_object_mut().unwrap().remove("pq_signature");
        assert!(verify_manifest_with(&pk, &none).is_err());
        let mut junk = m.clone();
        junk["pq_signature"] = json!("not base64 !!");
        assert!(verify_manifest_with(&pk, &junk).is_err());
        let mut other = sample();
        let other_pk = signed(&mut other);
        assert!(verify_manifest_with(&other_pk, &m).is_err(), "signature d'une autre clé");
    }

    #[test]
    fn shipped_key_rejects_a_test_signature() {
        let mut m = sample();
        signed(&mut m);
        assert!(verify_manifest(&m).is_err());
    }
}
