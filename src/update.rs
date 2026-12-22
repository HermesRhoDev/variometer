//! Recherche et installation des nouvelles versions publiées sur GitHub.

use crate::Result;
use semver::Version;
use serde::Deserialize;
use sha2::{Digest, Sha256};
use std::{
    fmt::Write as _,
    fs,
    path::{Path, PathBuf},
    thread,
    time::Duration,
};
use ureq::{
    tls::{RootCerts, TlsConfig, TlsProvider},
    Agent,
};

pub const CURRENT: &str = env!("CARGO_PKG_VERSION");
/// Dernière version stable : GitHub en exclut les brouillons et les préversions.
const LATEST: &str = "https://api.github.com/repos/HermesRhoDev/variometer/releases/latest";
const DOWNLOADS: &str = "https://github.com/HermesRhoDev/variometer/releases/download/";
pub const RELEASE_PAGE: &str = "https://github.com/HermesRhoDev/variometer/releases/latest";
const ASSET: &str = "variometre.exe";
const MAX_INFO: u64 = 1024 * 1024;
const MAX_EXE: u64 = 100 * 1024 * 1024;

/// Version plus récente que celle qui tourne.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Update {
    pub version: Version,
    url: String,
    /// Empreinte SHA-256 calculée par GitHub, en hexadécimal.
    sha256: String,
}

#[derive(Deserialize)]
struct Release {
    tag_name: String,
    #[serde(default)]
    assets: Vec<Asset>,
}

#[derive(Deserialize)]
struct Asset {
    name: String,
    browser_download_url: String,
    digest: Option<String>,
}

/// Cherche une version stable plus récente.
pub fn check() -> Result<Option<Update>> {
    let body = get(LATEST, Duration::from_secs(15), MAX_INFO)?;
    find_update(&body, &Version::parse(CURRENT)?)
}

/// Télécharge la version, la vérifie et remplace le programme. Renvoie son chemin.
pub fn install(update: &Update) -> Result<PathBuf> {
    let exe = std::env::current_exe()?;
    let bytes = get(&update.url, Duration::from_mins(5), MAX_EXE)?;
    if sha256(&bytes) != update.sha256 {
        return Err("le fichier téléchargé ne correspond pas à son empreinte".into());
    }
    replace(&exe, &bytes)?;
    Ok(exe)
}

/// Supprime ce qu'a laissé la mise à jour précédente.
pub fn clean_up() {
    let Ok(exe) = std::env::current_exe() else {
        return;
    };
    let _ = fs::remove_file(sibling(&exe, "new"));
    let old = sibling(&exe, "old");
    // L'ancienne version peut mettre quelques secondes à se fermer.
    for _ in 0..10 {
        if !old.exists() || fs::remove_file(&old).is_ok() {
            return;
        }
        thread::sleep(Duration::from_secs(1));
    }
}

fn get(url: &str, timeout: Duration, limit: u64) -> std::result::Result<Vec<u8>, ureq::Error> {
    // Le TLS et les certificats sont ceux de Windows.
    let tls = TlsConfig::builder()
        .provider(TlsProvider::NativeTls)
        .root_certs(RootCerts::PlatformVerifier)
        .build();
    let agent: Agent = Agent::config_builder()
        .https_only(true)
        .timeout_global(Some(timeout))
        .user_agent("variometre")
        .tls_config(tls)
        .build()
        .into();
    agent
        .get(url)
        .call()?
        .body_mut()
        .with_config()
        .limit(limit)
        .read_to_vec()
}

fn find_update(body: &[u8], current: &Version) -> Result<Option<Update>> {
    let release: Release = serde_json::from_slice(body)?;
    let tag = &release.tag_name;
    let version = Version::parse(tag.strip_prefix('v').unwrap_or(tag))?;
    if version <= *current || !version.pre.is_empty() {
        return Ok(None);
    }
    let asset = release
        .assets
        .into_iter()
        .find(|asset| asset.name == ASSET)
        .ok_or("version publiée sans programme")?;
    if !asset.browser_download_url.starts_with(DOWNLOADS) {
        return Err("adresse de téléchargement inattendue".into());
    }
    let sha256 = asset
        .digest
        .as_deref()
        .and_then(|digest| digest.strip_prefix("sha256:"))
        .ok_or("version publiée sans empreinte")?
        .to_ascii_lowercase();
    Ok(Some(Update {
        version,
        url: asset.browser_download_url,
        sha256,
    }))
}

fn sha256(bytes: &[u8]) -> String {
    Sha256::digest(bytes)
        .iter()
        .fold(String::new(), |mut hex, byte| {
            let _ = write!(hex, "{byte:02x}");
            hex
        })
}

/// Ajoute un suffixe au nom du programme : `variometre.exe` devient `variometre.exe.old`.
fn sibling(exe: &Path, suffix: &str) -> PathBuf {
    let mut name = exe.as_os_str().to_owned();
    name.push(".");
    name.push(suffix);
    name.into()
}

/// Windows interdit d'écraser un programme ouvert, mais permet de le renommer.
fn replace(exe: &Path, bytes: &[u8]) -> std::io::Result<()> {
    let (new, old) = (sibling(exe, "new"), sibling(exe, "old"));
    fs::write(&new, bytes)?;
    if old.exists() {
        fs::remove_file(&old)?;
    }
    fs::rename(exe, &old)?;
    fs::rename(&new, exe).inspect_err(|_| {
        // En cas d'échec, l'ancienne version reprend sa place.
        let _ = fs::rename(&old, exe);
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn release(tag: &str, url: &str, digest: &str) -> Vec<u8> {
        format!(
            r#"{{"tag_name":"{tag}","assets":[
                {{"name":"notes.txt","browser_download_url":"x","digest":null}},
                {{"name":"variometre.exe","browser_download_url":"{url}","digest":{digest}}}]}}"#
        )
        .into_bytes()
    }

    fn find(tag: &str) -> Option<String> {
        let body = release(tag, &format!("{DOWNLOADS}x/{ASSET}"), "\"sha256:AB\"");
        find_update(&body, &Version::new(1, 9, 0))
            .unwrap()
            .map(|update| update.version.to_string())
    }

    #[test]
    fn offers_only_newer_stable_versions() {
        assert_eq!(find("v1.10.0").as_deref(), Some("1.10.0"));
        assert_eq!(find("2.0.0").as_deref(), Some("2.0.0"));
        for tag in ["v1.9.0", "v1.8.9", "v2.0.0-beta.1"] {
            assert_eq!(find(tag), None, "{tag}");
        }
    }

    #[test]
    fn rejects_unsafe_releases() {
        let current = Version::new(1, 0, 0);
        let good = format!("{DOWNLOADS}v2.0.0/{ASSET}");
        for body in [
            release(
                "v2.0.0",
                "https://exemple.com/variometre.exe",
                "\"sha256:ab\"",
            ),
            release("v2.0.0", &good, "null"),
            release("v2.0.0", &good, "\"md5:ab\""),
            release("autre", &good, "\"sha256:ab\""),
            br#"{"tag_name":"v2.0.0"}"#.to_vec(),
            b"<html>".to_vec(),
        ] {
            assert!(find_update(&body, &current).is_err());
        }
    }

    #[test]
    fn computes_sha256() {
        assert_eq!(
            sha256(b"abc"),
            "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
        );
    }

    /// Dossier temporaire propre à un test.
    fn temp_dir(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("variometre-{name}-{}", std::process::id()));
        fs::create_dir_all(&dir).unwrap();
        dir
    }

    #[test]
    fn replaces_program_and_keeps_previous_one_aside() {
        let dir = temp_dir("replace");
        let exe = dir.join(ASSET);
        fs::write(&exe, "1").unwrap();
        for (new, previous) in [("2", "1"), ("3", "2")] {
            replace(&exe, new.as_bytes()).unwrap();
            assert_eq!(fs::read_to_string(&exe).unwrap(), new);
            assert_eq!(fs::read_to_string(sibling(&exe, "old")).unwrap(), previous);
            assert!(!sibling(&exe, "new").exists());
        }
        fs::remove_dir_all(dir).unwrap();
    }

    #[cfg(windows)]
    #[test]
    fn replaces_a_running_program() {
        let dir = temp_dir("running");
        let exe = dir.join(ASSET);
        fs::copy(r"C:\Windows\System32\ping.exe", &exe).unwrap();
        let mut running = std::process::Command::new(&exe)
            .args(["-n", "30", "127.0.0.1"])
            .stdout(std::process::Stdio::null())
            .spawn()
            .unwrap();
        let result = replace(&exe, b"nouveau");
        let still_running = running.try_wait().unwrap().is_none();
        running.kill().unwrap();
        running.wait().unwrap();
        result.unwrap();
        assert!(still_running);
        assert_eq!(fs::read(&exe).unwrap(), b"nouveau");
        fs::remove_dir_all(dir).unwrap();
    }

    /// Vérifie la connexion réelle. Une réponse d'erreur de GitHub (404, quota) suffit.
    #[test]
    #[ignore = "demande un accès à Internet"]
    fn reaches_github() {
        match get(LATEST, Duration::from_secs(15), MAX_INFO) {
            Ok(_) | Err(ureq::Error::StatusCode(_)) => {}
            Err(e) => panic!("{e}"),
        }
    }
}
