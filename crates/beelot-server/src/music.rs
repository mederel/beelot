//! The table music (US-296, US-297): the release's zip is downloaded once into `BEELOT_MUSIC_DIR`, checked against its SHA-256,
//! unpacked into `sets/<theme>-<mode>/NN.mp3` and listed in `sets.json`. The server serves that folder, so the browser plays the
//! sets; until then, or when the feature is off, the seven loops in the frontend play. The download runs in the background, so
//! the server starts serving at once, and the new sets go live only after every file is unpacked.

use std::fs;
use std::io;
use std::path::{Component, Path, PathBuf};

use serde::Serialize;
use sha2::{Digest, Sha256};
use tokio::io::AsyncWriteExt;

/// The release that the game fetches by default: the music-v1 release of the repository (see `tools/music/`).
pub const DEFAULT_URL: &str =
    "https://github.com/mederel/beelot/releases/download/music-v1/music-v1.zip";
/// The SHA-256 of that zip.
pub const DEFAULT_SHA256: &str = "9ddf3cc3cc60adae7e6d9a2a8a494248cdbf4bfbbfa1ec4a6814cad53dc29ac9";

/// Where the sets come from and where they are kept. `dir` is `None` when the feature is off.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MusicSettings {
    pub dir: PathBuf,
    pub url: String,
    pub sha256: String,
}

#[derive(Debug, thiserror::Error)]
pub enum MusicError {
    #[error("download failed: {0}")]
    Download(#[from] reqwest::Error),
    #[error("file error: {0}")]
    Io(#[from] io::Error),
    #[error("archive error: {0}")]
    Archive(#[from] zip::result::ZipError),
    #[error("the download's SHA-256 does not match")]
    Checksum,
    #[error("an archive entry has an unsafe name")]
    UnsafeEntry,
}

#[derive(Debug, Serialize, PartialEq, Eq)]
pub struct SetEntry {
    pub key: String,
    pub theme: String,
    pub mode: String,
    pub tracks: Vec<String>,
}

/// Splits a track's file name into its set and number: `comic-night-03.mp3` is set `comic-night`, number `03`.
pub fn parse_track(name: &str) -> Option<(String, String, String, String)> {
    let stem = name.strip_suffix(".mp3")?;
    let (rest, number) = stem.rsplit_once('-')?;
    if number.len() != 2 || !number.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    let (theme, mode) = rest.rsplit_once('-')?;
    if mode != "day" && mode != "night" || theme.is_empty() {
        return None;
    }
    Some((
        format!("{theme}-{mode}"),
        theme.to_string(),
        mode.to_string(),
        number.to_string(),
    ))
}

/// True when the folder holds the sets of this release (its VERSION file names the checksum).
pub fn installed(settings: &MusicSettings) -> bool {
    fs::read_to_string(settings.dir.join("VERSION"))
        .map(|version| version.trim() == settings.sha256)
        .unwrap_or(false)
        && settings.dir.join("sets.json").is_file()
}

/// Unpacks the zip's track files into `staging/sets/<key>/NN.mp3` and returns the sets, in key order. Entries that are not
/// tracks are skipped, and a name that would leave the folder is refused.
pub fn unpack(zip_path: &Path, staging: &Path) -> Result<Vec<SetEntry>, MusicError> {
    let mut archive = zip::ZipArchive::new(fs::File::open(zip_path)?)?;
    let mut sets: std::collections::BTreeMap<String, SetEntry> = Default::default();
    for index in 0..archive.len() {
        let mut entry = archive.by_index(index)?;
        if entry.is_dir() {
            continue;
        }
        let enclosed = entry.enclosed_name().ok_or(MusicError::UnsafeEntry)?;
        let Some(name) = enclosed.file_name().and_then(|n| n.to_str()) else {
            continue;
        };
        if enclosed
            .components()
            .any(|part| !matches!(part, Component::Normal(_)))
        {
            return Err(MusicError::UnsafeEntry);
        }
        let Some((key, theme, mode, number)) = parse_track(name) else {
            continue;
        };
        let folder = staging.join("sets").join(&key);
        fs::create_dir_all(&folder)?;
        let target = folder.join(format!("{number}.mp3"));
        let mut out = fs::File::create(&target)?;
        io::copy(&mut entry, &mut out)?;
        let set = sets.entry(key.clone()).or_insert_with(|| SetEntry {
            key,
            theme,
            mode,
            tracks: Vec::new(),
        });
        set.tracks.push(format!("sets/{}/{number}.mp3", set.key));
    }
    let mut out: Vec<SetEntry> = sets.into_values().collect();
    for set in &mut out {
        set.tracks.sort();
    }
    Ok(out)
}

/// Streams the zip to `path` and checks its SHA-256 as it goes; a mismatch removes the file.
async fn download(
    client: &reqwest::Client,
    url: &str,
    path: &Path,
    sha256: &str,
) -> Result<(), MusicError> {
    let mut response = client.get(url).send().await?.error_for_status()?;
    let mut file = tokio::fs::File::create(path).await?;
    let mut hasher = Sha256::new();
    while let Some(chunk) = response.chunk().await? {
        hasher.update(&chunk);
        file.write_all(&chunk).await?;
    }
    file.flush().await?;
    let digest: String = hasher
        .finalize()
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect();
    if digest != sha256 {
        let _ = tokio::fs::remove_file(path).await;
        return Err(MusicError::Checksum);
    }
    Ok(())
}

/// Installs the sets when the folder does not hold them yet. Returns `Ok(true)` when it installed them, `Ok(false)` when they
/// were already there.
pub async fn ensure(settings: &MusicSettings) -> Result<bool, MusicError> {
    if installed(settings) {
        return Ok(false);
    }
    tokio::fs::create_dir_all(&settings.dir).await?;
    let zip_path = settings.dir.join("download.zip.part");
    let staging = settings.dir.join("staging");
    let _ = fs::remove_dir_all(&staging);
    let client = reqwest::Client::builder()
        .timeout(std::time::Duration::from_secs(1800))
        .build()?;
    download(&client, &settings.url, &zip_path, &settings.sha256).await?;

    let unpack_zip = zip_path.clone();
    let unpack_staging = staging.clone();
    let sets = tokio::task::spawn_blocking(move || unpack(&unpack_zip, &unpack_staging))
        .await
        .map_err(|error| io::Error::other(error.to_string()))??;

    // Swap in: the old sets go only after the new ones are all in place.
    let live = settings.dir.join("sets");
    let previous = settings.dir.join("sets.previous");
    let _ = fs::remove_dir_all(&previous);
    if live.exists() {
        fs::rename(&live, &previous)?;
    }
    fs::rename(staging.join("sets"), &live)?;
    fs::write(
        settings.dir.join("sets.json"),
        serde_json::to_vec_pretty(&sets).map_err(io::Error::other)?,
    )?;
    fs::write(settings.dir.join("VERSION"), &settings.sha256)?;
    let _ = fs::remove_dir_all(&previous);
    let _ = fs::remove_dir_all(&staging);
    let _ = fs::remove_file(&zip_path);
    Ok(true)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_track_name_gives_its_set_and_number() {
        assert_eq!(
            parse_track("classic-green-day-01.mp3"),
            Some((
                "classic-green-day".into(),
                "classic-green".into(),
                "day".into(),
                "01".into()
            ))
        );
        assert_eq!(parse_track("comic-night-7.mp3"), None);
        assert_eq!(parse_track("comic-dusk-01.mp3"), None);
        assert_eq!(parse_track("readme.txt"), None);
    }

    #[test]
    fn a_zip_is_unpacked_into_sets_and_a_bad_name_is_refused() {
        let dir = std::env::temp_dir().join(format!("beelot-music-test-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        let zip_path = dir.join("music.zip");
        {
            let file = fs::File::create(&zip_path).unwrap();
            let mut writer = zip::ZipWriter::new(file);
            let stored = zip::write::SimpleFileOptions::default()
                .compression_method(zip::CompressionMethod::Stored);
            writer.start_file("ruby-night-02.mp3", stored).unwrap();
            io::Write::write_all(&mut writer, b"one").unwrap();
            writer.start_file("ruby-night-01.mp3", stored).unwrap();
            io::Write::write_all(&mut writer, b"two").unwrap();
            writer.finish().unwrap();
        }
        let staging = dir.join("staging");
        let sets = unpack(&zip_path, &staging).unwrap();
        assert_eq!(sets.len(), 1);
        assert_eq!(
            sets[0].tracks,
            vec!["sets/ruby-night/01.mp3", "sets/ruby-night/02.mp3"]
        );
        assert_eq!(
            fs::read(staging.join("sets/ruby-night/01.mp3")).unwrap(),
            b"two"
        );
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn an_installed_folder_is_recognised_by_its_version_file() {
        let dir =
            std::env::temp_dir().join(format!("beelot-music-installed-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        let settings = MusicSettings {
            dir: dir.clone(),
            url: DEFAULT_URL.into(),
            sha256: "abc".into(),
        };
        assert!(!installed(&settings));
        fs::write(dir.join("sets.json"), "[]").unwrap();
        fs::write(dir.join("VERSION"), "abc").unwrap();
        assert!(installed(&settings));
        let _ = fs::remove_dir_all(&dir);
    }
}
