//! Moving to another computer: the sources, favourites, what was watched, the
//! reminders and the settings in one file, and that file taken in again. Nothing
//! secret goes in it (passwords stay in the system's keychain: an Xtream login
//! asks for its password again), nor what belongs to the computer (the folder
//! recorded into, the speaker picked). Taking a file in adds to what's there and
//! changes nothing else.

use serde_json::{Value, json};
use std::collections::BTreeMap;
use std::path::Path;

/// What a file holds says it's this.
const FORMAT: &str = "haze-settings";
const VERSION: u64 = 1;

/// Settings that go along: how haze looks and behaves, not this computer's.
const SETTINGS: [&str; 6] = ["theme", "picture", "multiview", "night", "pin", "picture_delays"];

/// What was taken in from a file.
#[derive(Debug, Default, PartialEq)]
pub struct Taken {
    /// Sources new here.
    pub sources: usize,
    /// Of them, Xtream logins whose password has to be typed again (their names).
    pub need_password: Vec<String>,
    pub favorites: usize,
    pub settings: usize,
}

/// Everything worth taking along, from the settings folder `dir`.
pub fn export(dir: &Path) -> Value {
    let read = |name: &str| read_json(&dir.join(name));
    let conf = settings_conf(dir);
    let settings: serde_json::Map<String, Value> =
        SETTINGS.iter().filter_map(|k| conf.get(*k).map(|v| (k.to_string(), Value::from(v.as_str())))).collect();
    json!({
        "format": FORMAT,
        "version": VERSION,
        "settings": settings,
        "sources": read("sources.json"),
        "marks": read("marks.json"),
        "progress": read("progress.json"),
        "reminders": read("reminders.json"),
    })
}

/// Take what `file` holds into the settings folder `dir`, alongside what's there.
pub fn import(dir: &Path, file: &Value) -> Result<Taken, String> {
    if file["format"].as_str() != Some(FORMAT) {
        return Err("that isn't a haze settings file".into());
    }
    if file["version"].as_u64().is_none_or(|v| v > VERSION) {
        return Err("that file is from a newer haze: update this one first".into());
    }
    let mut taken = Taken::default();

    // Sources: new ones are added; one already here (the same playlist or login)
    // keeps its id here, and what the file has for it follows.
    let mut sources = read_json(&dir.join("sources.json")).as_array().cloned().unwrap_or_default();
    let mut ids = BTreeMap::new();
    for s in file["sources"].as_array().into_iter().flatten() {
        let Some(id) = s["id"].as_str() else { continue };
        if let Some(same) = sources.iter().find(|h| same_source(h, s)) {
            ids.insert(id.to_string(), same["id"].as_str().unwrap_or(id).to_string());
            continue;
        }
        let mut s = s.clone();
        if sources.iter().any(|h| h["id"] == s["id"]) {
            s["id"] = Value::from(super::new_id());
        }
        ids.insert(id.to_string(), s["id"].as_str().unwrap_or(id).to_string());
        if s["kind"] == "xtream" {
            taken.need_password.push(s["name"].as_str().unwrap_or("Source").to_string());
        }
        taken.sources += 1;
        sources.push(s);
    }
    let id = |v: &Value| ids.get(v.as_str().unwrap_or_default()).map_or_else(|| v.clone(), |i| Value::from(i.as_str()));

    // Favourites and recently watched: pairs of source and channel.
    let mut marks = read_json(&dir.join("marks.json"));
    for list in ["favorites", "recent"] {
        let mut here = marks[list].as_array().cloned().unwrap_or_default();
        for pair in file["marks"][list].as_array().into_iter().flatten() {
            let pair = json!([id(&pair[0]), pair[1]]);
            if !here.contains(&pair) {
                here.push(pair);
                if list == "favorites" {
                    taken.favorites += 1;
                }
            }
        }
        marks[list] = Value::from(here);
    }

    // How far films and episodes were watched: what's here wins.
    let mut progress = read_json(&dir.join("progress.json")).as_array().cloned().unwrap_or_default();
    for w in file["progress"].as_array().into_iter().flatten() {
        let mut w = w.clone();
        w["source"] = id(&w["source"]);
        if !progress.iter().any(|h| h["source"] == w["source"] && h["key"] == w["key"]) {
            progress.push(w);
        }
    }

    // Reminders.
    let mut reminders = read_json(&dir.join("reminders.json"))["reminders"].as_array().cloned().unwrap_or_default();
    for r in file["reminders"]["reminders"].as_array().into_iter().flatten() {
        let mut r = r.clone();
        r["source"] = id(&r["source"]);
        if !reminders.iter().any(|h| h["source"] == r["source"] && h["channel"] == r["channel"] && h["start"] == r["start"]) {
            reminders.push(r);
        }
    }

    // Settings: the file's, for those that go along.
    let changes: Vec<(&str, String)> = SETTINGS.iter().filter_map(|k| Some((*k, file["settings"][*k].as_str()?.to_string()))).collect();
    taken.settings = changes.len();

    let write = |name: &str, v: &Value| {
        crate::settings::save_file(&dir.join(name), serde_json::to_string_pretty(v).unwrap_or_default().as_bytes())
            .map_err(|e| e.to_string())
    };
    write("sources.json", &Value::from(sources))?;
    write("marks.json", &marks)?;
    write("progress.json", &Value::from(progress))?;
    write("reminders.json", &json!({ "reminders": reminders }))?;
    let conf = dir.join("settings.conf");
    let text = std::fs::read_to_string(&conf).unwrap_or_default();
    crate::settings::save_file(&conf, crate::settings::merge(&text, &changes).as_bytes()).map_err(|e| e.to_string())?;
    Ok(taken)
}

/// The same playlist, or the same login on the same server.
fn same_source(a: &Value, b: &Value) -> bool {
    a["kind"] == b["kind"]
        && match a["kind"].as_str() {
            Some("playlist") => a["location"] == b["location"],
            Some("xtream") => a["server"] == b["server"] && a["user"] == b["user"],
            _ => false,
        }
}

fn settings_conf(dir: &Path) -> BTreeMap<String, String> {
    crate::settings::entries(&std::fs::read_to_string(dir.join("settings.conf")).unwrap_or_default())
}

fn read_json(path: &Path) -> Value {
    std::fs::read_to_string(path).ok().and_then(|t| serde_json::from_str(&t).ok()).unwrap_or(Value::Null)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A folder of its own for each call: tests run side by side.
    fn folder(name: &str) -> std::path::PathBuf {
        static MADE: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0);
        let n = MADE.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        let dir = std::env::temp_dir().join(format!("haze-transfer-{}-{name}-{n}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        dir
    }

    fn put(dir: &Path, name: &str, text: &str) {
        std::fs::write(dir.join(name), text).unwrap();
    }

    fn old_computer() -> std::path::PathBuf {
        let dir = folder("old");
        put(&dir, "settings.conf", "theme=dark\nnight=true\nrecord_folder=/Users/me/Movies\noutput=Kitchen\nvolume=0.500\n");
        put(
            &dir,
            "sources.json",
            r#"[{"id":"aaaa","name":"Home list","kind":"playlist","location":"https://x.tv/list.m3u","epg":null},
                {"id":"bbbb","name":"Provider","kind":"xtream","server":"http://line.tv:8080","user":"me"}]"#,
        );
        put(&dir, "marks.json", r#"{"favorites":[["aaaa","hrt1"],["bbbb","ch7"]],"recent":[["aaaa","hrt2"]]}"#);
        put(&dir, "progress.json", r#"[{"source":"bbbb","key":"film1","position":600.0,"duration":6000.0}]"#);
        put(&dir, "reminders.json", r#"{"reminders":[{"source":"aaaa","channel":"hrt1","title":"News","start":100,"stop":200}]}"#);
        dir
    }

    #[test]
    fn takes_along_what_matters_and_not_this_computers_things() {
        let file = export(&old_computer());
        assert_eq!(file["settings"], json!({"theme": "dark", "night": "true"}));
        assert_eq!(file["sources"].as_array().unwrap().len(), 2);
        assert_eq!(file["marks"]["favorites"][1], json!(["bbbb", "ch7"]));
        let text = file.to_string();
        assert!(!text.contains("record_folder") && !text.contains("Kitchen") && !text.contains("password"));
    }

    #[test]
    fn a_new_computer_gets_it_all() {
        let file = export(&old_computer());
        let new = folder("new");
        let taken = import(&new, &file).unwrap();
        assert_eq!(taken, Taken { sources: 2, need_password: vec!["Provider".into()], favorites: 2, settings: 2 });
        let conf = settings_conf(&new);
        assert_eq!((conf["theme"].as_str(), conf["night"].as_str()), ("dark", "true"));
        assert_eq!(read_json(&new.join("progress.json"))[0]["key"], "film1");
        assert_eq!(read_json(&new.join("reminders.json"))["reminders"][0]["title"], "News");
    }

    #[test]
    fn adds_to_what_is_there_and_follows_a_source_already_here() {
        let file = export(&old_computer());
        let here = folder("here");
        // The same playlist is here under another id, with a favourite of its own;
        // and another source has the id the file's login has.
        put(
            &here,
            "sources.json",
            r#"[{"id":"zzzz","name":"Mine","kind":"playlist","location":"https://x.tv/list.m3u","epg":null},
                {"id":"bbbb","name":"Other","kind":"playlist","location":"/films.m3u","epg":null}]"#,
        );
        put(&here, "marks.json", r#"{"favorites":[["zzzz","hrt1"]],"recent":[]}"#);
        put(&here, "settings.conf", "theme=light\nvolume=0.300\n");
        let taken = import(&here, &file).unwrap();
        assert_eq!((taken.sources, taken.favorites), (1, 1), "the playlist is here already, and so is its favourite");
        let sources = read_json(&here.join("sources.json"));
        let ids: Vec<&str> = sources.as_array().unwrap().iter().map(|s| s["id"].as_str().unwrap()).collect();
        assert_eq!(ids.len(), 3);
        assert_eq!(&ids[..2], ["zzzz", "bbbb"]);
        let login = ids[2];
        assert_ne!(login, "bbbb", "the login gets an id of its own");
        let marks = read_json(&here.join("marks.json"));
        assert_eq!(marks["favorites"], json!([["zzzz", "hrt1"], [login, "ch7"]]));
        assert_eq!(marks["recent"], json!([["zzzz", "hrt2"]]));
        assert_eq!(read_json(&here.join("progress.json"))[0]["source"], login);
        let conf = settings_conf(&here);
        assert_eq!((conf["theme"].as_str(), conf["volume"].as_str()), ("dark", "0.300"), "this computer's own settings stay");
    }

    #[test]
    fn turns_away_other_files() {
        let dir = folder("other");
        assert!(import(&dir, &json!({"something": "else"})).is_err());
        assert!(import(&dir, &json!({"format": FORMAT, "version": 99})).unwrap_err().contains("newer"));
    }
}
