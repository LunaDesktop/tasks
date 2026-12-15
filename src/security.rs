//! Odczyt stanu `luna-security` dla menedżera zadań.
//!
//! Aplikacja nie zależy od crate'a `luna` (ma własny workspace i lekkie
//! zależności), więc czyta te same pliki, które publikuje daemon:
//!
//! - `$XDG_RUNTIME_DIR/luna-security/state` — aktywności i oczekujące prośby (TSV),
//! - `~/.config/luna/security.conf` — zapisane decyzje `allow`/`deny`,
//! - `/etc/luna/security.enabled` — systemowy włącznik monitora,
//! - `$XDG_STATE_HOME/luna/security.log` — ostatnie wpisy dziennika.
//!
//! Decyzje „Zezwól/Odmów” dopisujemy do
//! `$XDG_RUNTIME_DIR/luna-security/decision`; daemon przetworzy je w kolejnym
//! ticku (bez D-Busa i bez uprawnień roota).

use std::io;
use std::path::PathBuf;

use libluna_core::config::{config_file, save_atomic};

/// Status aktywności z pliku stanu.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Status {
    Allowed,
    Ask,
    Denied,
}

impl Status {
    pub fn key(self) -> &'static str {
        match self {
            Status::Allowed => "allow",
            Status::Ask => "ask",
            Status::Denied => "deny",
        }
    }

    pub fn from_key(key: &str) -> Self {
        match key {
            "allow" => Status::Allowed,
            "deny" => Status::Denied,
            _ => Status::Ask,
        }
    }
}

/// Aktywna aplikacja zgłoszona przez `luna-security`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Activity {
    pub app: String,
    pub name: String,
    /// Klucze zdolności (`mic`, `camera`, `network`).
    pub caps: Vec<String>,
    pub pids: Vec<u32>,
    pub remote: Option<String>,
    pub status: Status,
}

/// Oczekująca prośba o zgodę.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Prompt {
    pub id: String,
    pub app: String,
    pub name: String,
    pub cap: String,
    pub remote: Option<String>,
}

/// Zapisana decyzja z `security.conf`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DecisionRow {
    pub app: String,
    pub allow: bool,
    pub caps: Vec<String>,
}

/// Cały stan widoczny w zakładce „Prywatność”.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct SecurityData {
    pub enabled: bool,
    pub activities: Vec<Activity>,
    pub prompts: Vec<Prompt>,
    pub decisions: Vec<DecisionRow>,
    pub log: Vec<String>,
}

impl SecurityData {
    /// Czy jest cokolwiek do pokazania (do pustego stanu w UI).
    pub fn is_empty(&self) -> bool {
        self.activities.is_empty() && self.prompts.is_empty() && self.decisions.is_empty()
    }
}

/// Katalog runtime `luna-security` (tworzony, gdy go brak).
pub fn runtime_dir() -> Option<PathBuf> {
    let base = std::env::var_os("XDG_RUNTIME_DIR")
        .filter(|value| !value.is_empty())
        .map(PathBuf::from)
        .unwrap_or_else(|| {
            let uid = unsafe { libc::getuid() };
            std::env::temp_dir().join(format!("luna-security-{uid}"))
        });
    let dir = base.join("luna-security");
    std::fs::create_dir_all(&dir).ok()?;
    Some(dir)
}

pub fn state_path() -> Option<PathBuf> {
    Some(runtime_dir()?.join("state"))
}

pub fn decision_path() -> Option<PathBuf> {
    Some(runtime_dir()?.join("decision"))
}

/// Systemowy włącznik; `LUNA_SECURITY_FLAG` ułatwia testy i podgląd.
pub fn flag_path() -> PathBuf {
    std::env::var_os("LUNA_SECURITY_FLAG")
        .filter(|value| !value.is_empty())
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("/etc/luna/security.enabled"))
}

fn log_path() -> Option<PathBuf> {
    let base = std::env::var_os("XDG_STATE_HOME")
        .filter(|value| !value.is_empty())
        .map(PathBuf::from)
        .or_else(|| {
            std::env::var_os("HOME").map(|home| PathBuf::from(home).join(".local/state"))
        })?;
    Some(base.join("luna/security.log"))
}

/// Czyta pełny stan „na teraz”.
pub fn load() -> SecurityData {
    let (activities, prompts) = state_path()
        .and_then(|path| std::fs::read_to_string(path).ok())
        .map(|text| parse_state(&text))
        .unwrap_or_default();

    let decisions = config_file("security.conf")
        .and_then(|path| std::fs::read_to_string(path).ok())
        .map(|text| parse_policy(&text))
        .unwrap_or_default();

    let enabled = std::fs::read_to_string(flag_path())
        .map(|text| parse_enabled(&text))
        .unwrap_or(true);

    let log = log_path()
        .and_then(|path| std::fs::read_to_string(path).ok())
        .map(|text| {
            let mut lines: Vec<&str> = text.lines().collect();
            if lines.len() > 12 {
                lines.drain(..lines.len() - 12);
            }
            lines.into_iter().map(str::to_owned).collect()
        })
        .unwrap_or_default();

    SecurityData {
        enabled,
        activities,
        prompts,
        decisions,
        log,
    }
}

/// Zapisuje decyzję dla prośby; daemon odczyta ją w kolejnym ticku.
pub fn decide(prompt_id: &str, allow: bool) -> io::Result<()> {
    let path =
        decision_path().ok_or_else(|| io::Error::other("brak katalogu runtime luna-security"))?;
    let mut text = std::fs::read_to_string(&path).unwrap_or_default();
    if !text.is_empty() && !text.ends_with('\n') {
        text.push('\n');
    }
    text.push_str(&decision_line(prompt_id, allow));
    save_atomic(&path, &text)
}

pub fn decision_line(prompt_id: &str, allow: bool) -> String {
    format!(
        "{}\t{}\t1\n",
        clean(prompt_id),
        if allow { "allow" } else { "deny" }
    )
}

pub fn parse_enabled(text: &str) -> bool {
    !matches!(
        text.trim().to_ascii_lowercase().as_str(),
        "0" | "off" | "false" | "no" | "disabled" | "wyłączony" | "wylaczony"
    )
}

/// Parsuje TSV z `luna-security/state`.
pub fn parse_state(text: &str) -> (Vec<Activity>, Vec<Prompt>) {
    let mut activities = Vec::new();
    let mut prompts = Vec::new();
    for line in text.lines() {
        let line = line.trim_end_matches(['\r', '\n']);
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        let fields: Vec<&str> = line.split('\t').collect();
        match fields.first().copied() {
            Some("activity") if fields.len() >= 8 => {
                activities.push(Activity {
                    app: fields[1].to_owned(),
                    name: fields[2].to_owned(),
                    caps: split_list(fields[3]),
                    pids: fields[4]
                        .split(',')
                        .filter_map(|value| value.trim().parse::<u32>().ok())
                        .collect(),
                    remote: (!fields[5].is_empty()).then(|| fields[5].to_owned()),
                    status: Status::from_key(fields[7]),
                });
            }
            Some("prompt") if fields.len() >= 7 => {
                prompts.push(Prompt {
                    id: fields[1].to_owned(),
                    app: fields[2].to_owned(),
                    name: fields[3].to_owned(),
                    cap: fields[4].to_owned(),
                    remote: (!fields[5].is_empty()).then(|| fields[5].to_owned()),
                });
            }
            _ => {}
        }
    }
    (activities, prompts)
}

/// Parsuje `security.conf` (`allow=`/`deny=<app>:<caps>`).
pub fn parse_policy(text: &str) -> Vec<DecisionRow> {
    let mut rows = Vec::new();
    for raw in text.lines() {
        let line = raw.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        let Some((key, value)) = line.split_once('=') else {
            continue;
        };
        let allow = match key.trim() {
            "allow" => true,
            "deny" => false,
            _ => continue,
        };
        let Some((app, caps)) = value.split_once(':') else {
            continue;
        };
        let app = app.trim();
        if app.is_empty() {
            continue;
        }
        rows.push(DecisionRow {
            app: app.to_owned(),
            allow,
            caps: split_list(caps),
        });
    }
    rows
}

fn split_list(value: &str) -> Vec<String> {
    value
        .split(',')
        .map(str::trim)
        .filter(|item| !item.is_empty())
        .map(str::to_owned)
        .collect()
}

fn clean(value: &str) -> String {
    value
        .chars()
        .map(|c| {
            if c == '\t' || c == '\n' || c == '\r' {
                ' '
            } else {
                c
            }
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_state_lines() {
        let text = "# v1\n\
            activity\tfirefox\tFirefox\tmic,network\t10,11\t1.1.1.1:443\t42\task\n\
            prompt\tfirefox:mic\tfirefox\tFirefox\tmic\t\t43\n\
            garbage\n";
        let (activities, prompts) = parse_state(text);
        assert_eq!(activities.len(), 1);
        assert_eq!(activities[0].app, "firefox");
        assert_eq!(activities[0].caps, vec!["mic", "network"]);
        assert_eq!(activities[0].pids, vec![10, 11]);
        assert_eq!(activities[0].remote.as_deref(), Some("1.1.1.1:443"));
        assert_eq!(activities[0].status, Status::Ask);
        assert_eq!(prompts.len(), 1);
        assert_eq!(prompts[0].id, "firefox:mic");
        assert_eq!(prompts[0].cap, "mic");
        assert!(prompts[0].remote.is_none());
    }

    #[test]
    fn parses_policy_rows() {
        let rows =
            parse_policy("# komentarz\nallow=firefox:network,mic\ndeny=steam:camera\nbroken\n");
        assert_eq!(rows.len(), 2);
        assert!(rows[0].allow);
        assert_eq!(rows[0].app, "firefox");
        assert_eq!(rows[0].caps, vec!["network", "mic"]);
        assert!(!rows[1].allow);
        assert_eq!(rows[1].caps, vec!["camera"]);
    }

    #[test]
    fn enabled_flag_parsing() {
        assert!(parse_enabled("1\n"));
        assert!(parse_enabled("on"));
        assert!(parse_enabled(""));
        assert!(!parse_enabled("0"));
        assert!(!parse_enabled("off"));
        assert!(!parse_enabled("disabled"));
    }

    #[test]
    fn decision_line_is_tab_separated_and_clean() {
        let line = decision_line("app\twith\nnewline:mic", true);
        assert_eq!(line, "app with newline:mic\tallow\t1\n");
        assert_eq!(
            decision_line("steam:camera", false),
            "steam:camera\tdeny\t1\n"
        );
    }
}
