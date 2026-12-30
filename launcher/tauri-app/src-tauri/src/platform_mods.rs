//! Resolve the exact bundled Edge/Nova JAR only when it needs installing.
//! SHA-1 is a platform lookup key, never the integrity check. The downloader
//! enforces the bundled SHA-256 and byte length for every transfer.
use crate::{catalog, downloader::CancelToken};
use reqwest::blocking::{Client, RequestBuilder};
use serde::{de::DeserializeOwned, Deserialize};
use std::time::Duration;

const MODRINTH_PROJECT: &str = "EYsVyax4";
const CURSEFORGE_PROJECT: u64 = 1081006;

#[derive(Debug)]
pub(crate) struct Package {
    sha1: String,
    pub size: u64,
    game: String,
    loader: &'static str,
}

pub(crate) fn pinned_package(sha256: &str) -> Result<Package, String> {
    let entry = catalog::bundled_catalog()
        .clients
        .into_iter()
        .find(|e| e.checksum.as_deref() == Some(sha256))
        .ok_or("Client JAR is not in the bundled release catalog")?;
    let sha1 = entry
        .platform_sha1
        .filter(|s| s.len() == 40 && s.bytes().all(|b| b.is_ascii_hexdigit()))
        .ok_or("Missing or invalid platform SHA-1")?;
    let size = entry
        .file_size
        .filter(|n| *n > 0)
        .ok_or("Missing client JAR size")? as u64;
    let (game, loader) = match entry.version_type.as_str() {
        "EDGE" => ("1.8.9".to_owned(), "forge"),
        "NOVA" => (
            entry.game_version.ok_or("Missing Nova game version")?,
            "fabric",
        ),
        _ => return Err("Unsupported client".into()),
    };
    Ok(Package {
        sha1,
        size,
        game,
        loader,
    })
}

fn metadata<T: DeserializeOwned>(request: RequestBuilder) -> Result<T, String> {
    let response = request.send().map_err(|e| e.without_url().to_string())?;
    if !response.status().is_success() {
        return Err(format!("HTTP {}", response.status()));
    }
    response
        .json()
        .map_err(|_| "Invalid platform metadata".into())
}

fn cdn_url(raw: &str, domain: &str) -> Result<String, String> {
    let url = reqwest::Url::parse(raw).map_err(|_| "Invalid download URL")?;
    let host = url.host_str().unwrap_or_default();
    if url.scheme() != "https"
        || !url.username().is_empty()
        || url.password().is_some()
        || url.port().is_some()
        || !(host == domain || host.ends_with(&format!(".{domain}")))
        || !url.path().to_ascii_lowercase().ends_with(".jar")
    {
        return Err("Unexpected platform download URL".into());
    }
    Ok(url.into())
}

#[derive(Deserialize)]
struct Version {
    project_id: String,
    version_type: String,
    loaders: Vec<String>,
    game_versions: Vec<String>,
    files: Vec<crate::ModrinthVersionFile>,
}

fn modrinth_url(version: Version, pin: &Package) -> Result<String, String> {
    if version.project_id != MODRINTH_PROJECT
        || version.version_type != "release"
        || !version.loaders.iter().any(|l| l == pin.loader)
        || !version.game_versions.contains(&pin.game)
    {
        return Err("No matching FPSMaster release for this game and loader".into());
    }
    let file = version
        .files
        .into_iter()
        .find(|f| {
            f.size == Some(pin.size)
                && f.hashes
                    .get("sha1")
                    .is_some_and(|s| s.eq_ignore_ascii_case(&pin.sha1))
        })
        .ok_or("No matching release JAR")?;
    cdn_url(&file.url, "cdn.modrinth.com")
}

fn modrinth(client: &Client, pin: &Package) -> Result<String, String> {
    let request = client.get(format!(
        "https://api.modrinth.com/v2/version_file/{}?algorithm=sha1",
        pin.sha1
    ));
    modrinth_url(metadata(request)?, pin)
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct File {
    mod_id: u64,
    release_type: u32,
    is_available: bool,
    game_versions: Vec<String>,
    file_length: u64,
    hashes: Vec<FileHash>,
    download_url: Option<String>,
}

#[derive(Deserialize)]
struct FileHash {
    algo: u8,
    value: String,
}

#[derive(Deserialize)]
struct Files {
    data: Vec<File>,
    pagination: Pagination,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Pagination {
    total_count: usize,
}

fn matches_file(file: &File, pin: &Package) -> bool {
    file.mod_id == CURSEFORGE_PROJECT
        && file.is_available
        && file.release_type == 1
        && file.file_length == pin.size
        && file.game_versions.contains(&pin.game)
        && file
            .hashes
            .iter()
            .any(|h| h.algo == 1 && h.value.eq_ignore_ascii_case(&pin.sha1))
}

fn curseforge(
    client: &Client,
    pin: &Package,
    key: &str,
    cancel: &CancelToken,
) -> Result<String, String> {
    let key = crate::normalize_curseforge_api_key(key)?;
    let loader = crate::curseforge_mod_loader_type(Some(pin.loader))
        .ok_or("Unknown loader")?
        .to_string();
    let mut index = 0;
    // The API limits pagination to the first 10,000 results.
    while index < 10_000 {
        cancel.check()?;
        let request = client
            .get(format!(
                "https://api.curseforge.com/v1/mods/{CURSEFORGE_PROJECT}/files"
            ))
            .header("x-api-key", &key)
            .query(&[
                ("gameVersion", pin.game.as_str()),
                ("modLoaderType", loader.as_str()),
                ("pageSize", "50"),
                ("index", &index.to_string()),
            ]);
        let page: Files = metadata(request)?;
        if let Some(file) = page.data.iter().find(|file| matches_file(file, pin)) {
            // Respect distribution restrictions. Never construct a CDN URL from a file ID.
            return cdn_url(
                file.download_url
                    .as_deref()
                    .ok_or("No authorized download URL")?,
                "forgecdn.net",
            );
        }
        if page.data.is_empty() {
            break;
        }
        index += page.data.len();
        if index >= page.pagination.total_count {
            break;
        }
    }
    Err("No matching FPSMaster release JAR".into())
}

fn metadata_client() -> Result<Client, String> {
    // Do not forward CurseForge credentials through metadata redirects.
    Client::builder()
        .user_agent(concat!(
            "FPSMasterTeam/FPSMasterLauncher/",
            env!("CARGO_PKG_VERSION"),
            " (https://github.com/FPSMasterTeam/FPSMaster)"
        ))
        .redirect(reqwest::redirect::Policy::none())
        .timeout(Duration::from_secs(10))
        .build()
        .map_err(|e| e.to_string())
}

pub(crate) fn download(
    pin: &Package,
    key: &str,
    cancel: &CancelToken,
    mut transfer: impl FnMut(&str) -> Result<(), String>,
) -> Result<(), String> {
    cancel.check()?;
    let client = metadata_client()?;
    let primary = modrinth(&client, pin).and_then(|url| transfer(&url));
    let Err(first) = primary else {
        return Ok(());
    };
    cancel.check()?;
    let secondary = curseforge(&client, pin, key, cancel).and_then(|url| transfer(&url));
    cancel.check()?;
    secondary.map_err(|second| {
        format!(
            "FPSMaster {} {}: Modrinth: {first}; CurseForge: {second}",
            pin.game, pin.loader
        )
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::downloader;
    use std::collections::HashSet;

    fn edge() -> Package {
        let entry = catalog::catalog_list_versions()
            .into_iter()
            .find(|e| e.version_type == "EDGE")
            .unwrap();
        pinned_package(entry.checksum.as_deref().unwrap()).unwrap()
    }

    #[test]
    fn bundled_clients_have_unique_pins_for_every_target() {
        let entries = catalog::catalog_list_versions();
        assert_eq!(entries.len(), 7);
        let mut targets = HashSet::new();
        let mut hashes = HashSet::new();
        for entry in entries {
            let pin = pinned_package(entry.checksum.as_deref().unwrap()).unwrap();
            assert!(targets.insert((pin.loader, pin.game)));
            assert!(hashes.insert(pin.sha1));
            assert!(entry.manifest_url.is_none());
        }
        assert!(targets.contains(&("forge", "1.8.9".into())));
        for game in ["1.19.2", "1.20.1", "1.21.1", "1.21.8", "1.21.11", "26.2"] {
            assert!(targets.contains(&("fabric", game.into())));
        }
        assert!(pinned_package(&"0".repeat(64)).is_err());
    }

    #[test]
    fn modrinth_requires_release_project_loader_game_and_exact_file() {
        let pin = edge();
        let url = "https://cdn.modrinth.com/data/EYsVyax4/versions/test/edge.jar";
        let mut record = serde_json::json!({
            "project_id": MODRINTH_PROJECT, "version_type":"release",
            "loaders":["forge"], "game_versions":["1.8.9"],
            "files":[
                {"url":"https://cdn.modrinth.com/unrelated.jar","filename":"unrelated.jar","primary":true},
                {"url":url,"filename":"edge.jar","size":pin.size,"hashes":{"sha1":pin.sha1}}
            ]
        });
        let select = |row: &serde_json::Value| {
            modrinth_url(serde_json::from_value(row.clone()).unwrap(), &pin)
        };
        assert_eq!(select(&record).unwrap(), url);
        for (key, value) in [
            ("version_type", serde_json::json!("beta")),
            ("project_id", serde_json::json!("other")),
            ("loaders", serde_json::json!(["fabric"])),
            ("game_versions", serde_json::json!(["1.21.1"])),
        ] {
            let mut changed = record.clone();
            changed[key] = value;
            assert!(select(&changed).is_err());
        }
        record["files"][1]["hashes"]["sha1"] = serde_json::json!("0".repeat(40));
        assert!(select(&record).is_err());
    }

    #[test]
    fn curseforge_rejects_beta_wrong_hash_game_size_and_unavailable_files() {
        let pin = edge();
        let mut file: File = serde_json::from_value(serde_json::json!({
            "modId":CURSEFORGE_PROJECT,"releaseType":1,"isAvailable":true,
            "fileLength":pin.size,"gameVersions":["1.8.9","Forge"],
            "hashes":[{"algo":1,"value":pin.sha1}]
        }))
        .unwrap();
        assert!(matches_file(&file, &pin));
        file.release_type = 2;
        assert!(!matches_file(&file, &pin));
        file.release_type = 1;
        file.is_available = false;
        assert!(!matches_file(&file, &pin));
        file.is_available = true;
        file.hashes[0].algo = 2;
        assert!(!matches_file(&file, &pin));
        file.hashes[0].algo = 1;
        file.file_length += 1;
        assert!(!matches_file(&file, &pin));
        file.file_length = pin.size;
        file.game_versions.clear();
        assert!(!matches_file(&file, &pin));
    }

    #[test]
    fn download_urls_require_platform_https_jar() {
        assert!(cdn_url("https://edge.forgecdn.net/files/a.jar", "forgecdn.net").is_ok());
        for url in [
            "http://edge.forgecdn.net/a.jar",
            "https://notforgecdn.net/a.jar",
            "https://forgecdn.net.example.org/a.jar",
            "https://edge.forgecdn.net/a.exe",
        ] {
            assert!(cdn_url(url, "forgecdn.net").is_err());
        }
    }

    #[test]
    #[ignore = "release check: reads real platform APIs and verifies published JARs"]
    fn verify_published_clients() {
        bundled_clients_have_unique_pins_for_every_target();
        let dir = tempfile::tempdir().unwrap();
        let client = metadata_client().unwrap();
        let cancel = CancelToken::new(None);
        let key = std::env::var("CURSEFORGE_API_KEY").unwrap_or_default();
        let mut missing = Vec::new();
        for entry in catalog::catalog_list_versions() {
            let sha256 = entry.checksum.unwrap();
            let pin = pinned_package(&sha256).unwrap();
            for (platform, result) in [
                ("Modrinth", modrinth(&client, &pin)),
                ("CurseForge", curseforge(&client, &pin, &key, &cancel)),
            ] {
                let label = format!("{platform} {} {}", pin.loader, pin.game);
                let target = dir.path().join(format!("{platform}-{sha256}.jar"));
                match result.and_then(|url| {
                    downloader::download(
                        &downloader::Request::single(&url, &target, &cancel)
                            .size(Some(pin.size))
                            .sha256(Some(&sha256)),
                    )
                }) {
                    Ok(()) => println!("{label}: verified"),
                    Err(e) => missing.push(format!("{label}: {e}")),
                }
            }
        }
        assert!(missing.is_empty(), "{}", missing.join("\n"));
    }
}
