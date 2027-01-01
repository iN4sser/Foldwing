//! The languages for translating on this computer. Mozilla trains them for Firefox and keeps them in public;
//! they are downloaded once, when the person agrees, and no email ever leaves the computer for them.
use crate::{net, store::{Res, oops}};
use foldwing_shared::text::Lang;
use sha2::{Digest, Sha256};
use std::{io::Read, path::{Path, PathBuf}};

const HOME: &str = "https://storage.googleapis.com/moz-fx-translations-data--303e-prod-translations-data/";
/// Pair, part, size, SHA-256 and place of every file. A file that differs is not used.
const LIST: &str = include_str!("languages.txt");

struct Part {
    pair: &'static str,
    name: &'static str,
    size: u64,
    sum: &'static str,
    path: &'static str,
}
fn parts() -> impl Iterator<Item = Part> {
    LIST.lines().filter_map(|l| {
        let [pair, name, size, sum, path] = l.split(' ').collect::<Vec<_>>()[..] else { return None };
        Some(Part { pair, name, size: size.parse().ok()?, sum, path })
    })
}
fn place(home: &Path, p: &Part) -> PathBuf {
    home.join("languages").join(format!("{}.{}", p.pair, p.name))
}
fn missing(home: &Path, pairs: &[String]) -> Vec<Part> {
    parts().filter(|p| pairs.iter().any(|n| n == p.pair) && !place(home, p).exists()).collect()
}
/// How many bytes have to be downloaded for these pairs.
pub fn to_get(home: &Path, pairs: &[String]) -> u64 {
    missing(home, pairs).iter().map(|p| p.size).sum()
}
/// How much of this computer's disk they fill now.
pub fn held(home: &Path) -> u64 {
    std::fs::read_dir(home.join("languages")).into_iter().flatten().flatten().filter_map(|f| f.metadata().ok()).map(|m| m.len()).sum()
}
pub fn forget(home: &Path) -> Res<()> {
    let d = home.join("languages");
    if d.exists() { std::fs::remove_dir_all(d).map_err(oops) } else { Ok(()) }
}
pub async fn get(home: &Path, pairs: &[String], told: impl Fn(f32)) -> Res<()> {
    let all = missing(home, pairs);
    let (size, mut have) = (all.iter().map(|p| p.size).sum::<u64>().max(1), 0u64);
    std::fs::create_dir_all(home.join("languages")).map_err(oops)?;
    for p in all {
        let mut r = net::HTTP.get(format!("{HOME}{}", p.path)).timeout(std::time::Duration::from_secs(900)).send().await.and_then(|r| r.error_for_status()).map_err(|_| "offline")?;
        let mut data = Vec::with_capacity(p.size as usize);
        while let Some(b) = r.chunk().await.map_err(|_| "offline")? {
            data.extend_from_slice(&b);
            if data.len() as u64 > p.size {
                return Err("no-language".into());
            }
            told((have + data.len() as u64) as f32 / size as f32 * 0.99);
        }
        if Sha256::digest(&data).iter().map(|b| format!("{b:02x}")).collect::<String>() != p.sum {
            return Err("no-language".into());
        }
        have += p.size;
        let to = place(home, &p);
        let open = move || -> std::io::Result<()> {
            let mut out = vec![];
            flate2::read::GzDecoder::new(&data[..]).read_to_end(&mut out)?;
            // Only a whole file gets the real name.
            let half = to.with_extension("half");
            std::fs::write(&half, out)?;
            std::fs::rename(half, to)
        };
        tokio::task::spawn_blocking(open).await.map_err(oops)?.map_err(|_| "no-write")?;
    }
    Ok(())
}
pub fn read(home: &Path, pair: &str, name: &str) -> Res<Vec<u8>> {
    let p = parts().find(|p| p.pair == pair && p.name == name).ok_or("no-language")?;
    std::fs::read(place(home, &p)).map_err(|_| "no-language".into())
}
/// The language an email is written in, if it is one the app can translate.
pub fn spoken(text: &str) -> String {
    use whatlang::{Detector, Lang as L};
    let code = |l: L| match l {
        L::Eng => "en",
        L::Ara => "ar",
        L::Spa => "es",
        L::Por => "pt",
        L::Fra => "fr",
        L::Deu => "de",
        L::Ita => "it",
        _ => "",
    };
    // Addresses say nothing about the language.
    let text: String = text.split_whitespace().filter(|w| !w.contains("://") && !w.contains('@')).take(400).collect::<Vec<_>>().join(" ");
    let ours = Detector::with_allowlist(vec![L::Eng, L::Ara, L::Spa, L::Por, L::Fra, L::Deu, L::Ita]);
    let found = match whatlang::detect(&text) {
        Some(i) if i.is_reliable() => code(i.lang()),
        Some(_) => ours.detect(&text).map(|i| code(i.lang())).unwrap_or_default(),
        None => "",
    };
    debug_assert!(found.is_empty() || Lang::ALL.iter().any(|l| l.code() == found));
    found.into()
}
#[test]
fn languages_are_told_apart() {
    for (t, l) in [
        ("Hi Layla, the weather looks perfect for Friday. I booked the two cars.", "en"),
        ("مساء الخير ليلى، جمعت اقتراحات الأعضاء لهذا الشهر", "ar"),
        ("Hola Layla: Ya están las fotos del taller de cerámica.", "es"),
        ("Olá Layla, a reunião foi adiada para terça-feira às dez horas.", "pt"),
        ("Bonjour, vous trouverez ci-joint le compte rendu de la réunion.", "fr"),
        ("Guten Tag, die Rechnung für den letzten Monat liegt bei.", "de"),
        ("Buongiorno, la riunione di domani è stata spostata alle dieci.", "it"),
        ("Добрый день, встреча перенесена на вторник в десять часов.", ""),
        ("123", ""),
    ] {
        assert_eq!(spoken(t), l, "{t}");
    }
}
#[test]
fn every_language_has_all_its_files() {
    for l in Lang::ALL.into_iter().filter(|l| *l != Lang::En) {
        for pair in [format!("{}-en", l.code()), format!("en-{}", l.code())] {
            assert_eq!(parts().filter(|p| p.pair == pair && p.sum.len() == 64 && p.path.ends_with(".gz")).count(), 3, "{pair}");
        }
    }
    let d = tempfile::tempdir().unwrap();
    assert!(to_get(d.path(), &["fr-en".into()]) > 20_000_000);
    assert!(read(d.path(), "fr-en", "../mail").is_err());
}
