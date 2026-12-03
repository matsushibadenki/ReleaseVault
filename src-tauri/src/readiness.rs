//! Vault checklist for each distribution and environment. Never reads credential values.
use crate::{
    expiry::{self, State as Expiry},
    model::{Document, Scope, ENVS},
};
use chrono::NaiveDate;
use serde::Serialize;

const UPDATER: &[&str] = &[
    "TAURI_SIGNING_PRIVATE_KEY",
    "TAURI_UPDATER_PUBLIC_KEY",
    "TAURI_UPDATER_ENDPOINT",
];
const GPG: &[&str] = &["GPG_KEY_ID", "GPG_PRIVATE_KEY"];
const PFX: &[&str] = &["WINDOWS_PFX", "WINDOWS_PFX_PASSWORD"];
const AZURE: &[&str] = &[
    "AZURE_TENANT_ID",
    "AZURE_CLIENT_ID",
    "AZURE_SIGNING_ENDPOINT",
];
const NOTARY_API: &[&str] = &["APPLE_API_ISSUER", "APPLE_API_KEY", "APPLE_API_KEY_P8"];
const NOTARY_ACCOUNT: &[&str] = &["APPLE_ID", "APPLE_PASSWORD"];

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum Requirement {
    Required,
    Conditional,
    Optional,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum State {
    Missing,
    Invalid,
    Expired,
    Soon,
}

#[derive(Serialize)]
pub struct Item {
    pub key: String,
    pub name: String,
    pub guide: String,
    pub requirement: Requirement,
    pub present: bool,
    pub issues: Vec<State>,
    pub expires: Option<String>,
    pub actions_name: Option<String>,
}

#[derive(Serialize)]
pub struct Channel {
    pub scope: Scope,
    pub project: String,
    pub items: Vec<Item>,
}

#[derive(Serialize)]
pub struct Overview {
    pub as_of: String,
    pub channels: Vec<Channel>,
}

fn baseline(target: &str) -> &[&str] {
    match target {
        "mac-direct" => &["APPLE_TEAM_ID", "APPLE_BUNDLE_ID", "RELEASE_REPOSITORY"],
        "mac-store" => &[
            "APPLE_TEAM_ID",
            "APPLE_BUNDLE_ID",
            "APPLE_STORE_CERTIFICATE",
            "APPLE_PROVISIONING_PROFILE",
            "APPLE_APP_SANDBOX",
        ],
        "ios" | "ipados" => &[
            "APPLE_TEAM_ID",
            "APPLE_BUNDLE_ID",
            "APPLE_STORE_CERTIFICATE",
            "APPLE_PROVISIONING_PROFILE",
        ],
        "android-play" => &[
            "ANDROID_PACKAGE_NAME",
            "PLAY_UPLOAD_KEYSTORE",
            "PLAY_UPLOAD_KEY_ALIAS",
            "PLAY_UPLOAD_KEYSTORE_PASSWORD",
        ],
        "android-apk" => &[
            "ANDROID_PACKAGE_NAME",
            "ANDROID_KEYSTORE",
            "ANDROID_KEY_ALIAS",
            "ANDROID_KEYSTORE_PASSWORD",
        ],
        "windows-direct" | "windows-exe" => &["WINDOWS_PUBLISHER"],
        "windows-msix" => &[
            "WINDOWS_PUBLISHER",
            "MS_STORE_PRODUCT_ID",
            "MS_PACKAGE_IDENTITY",
        ],
        "linux-flatpak" => &["FLATPAK_ID"],
        "linux-snap" => &["SNAPCRAFT_STORE_CREDENTIALS"],
        _ => &[],
    }
}

fn conditional(d: &Document, scope: &Scope) -> Vec<&'static str> {
    let has = |key: &str| d.entry(scope, key).is_ok() || d.actions_mapping(scope, key).is_some();
    let any = |keys: &[&str]| keys.iter().any(|key| has(key));
    let mut required = Vec::new();
    match scope.target.as_str() {
        "mac-direct" => {
            // Use a configured local signing identity or the export used by CI.
            if !has("APPLE_SIGNING_IDENTITY") || has("APPLE_CERTIFICATE") {
                required.push("APPLE_CERTIFICATE");
            } else {
                required.push("APPLE_SIGNING_IDENTITY");
            }
            // The generated build uses the API once the P8 has been configured.
            if has("APPLE_API_KEY_P8")
                || (any(NOTARY_API) && !NOTARY_ACCOUNT.iter().all(|key| has(key)))
            {
                required.extend_from_slice(NOTARY_API);
            } else {
                required.extend_from_slice(NOTARY_ACCOUNT);
            }
        }
        "windows-direct" | "windows-exe" => {
            if any(PFX) {
                required.extend_from_slice(PFX);
            }
            if any(AZURE) {
                required.extend_from_slice(AZURE);
            }
        }
        "linux-appimage" | "linux-deb" | "linux-rpm" => {
            if any(GPG) {
                required.extend_from_slice(GPG);
            }
        }
        _ => {}
    }
    if matches!(
        scope.target.as_str(),
        "mac-direct" | "windows-direct" | "windows-exe" | "linux-appimage"
    ) && (any(UPDATER) || has("TAURI_SIGNING_PRIVATE_KEY_PASSWORD"))
    {
        required.extend_from_slice(UPDATER);
    }
    required
}

fn channel(d: &Document, scope: Scope, project: &str, today: NaiveDate) -> Channel {
    let baseline = baseline(&scope.target);
    let conditional = conditional(d, &scope);
    let mut items = Vec::new();
    for def in d.defs(&scope).unwrap_or_default() {
        let key = def.key.as_str();
        let requirement = if def.guide == "custom" {
            Requirement::Optional
        } else if baseline.contains(&key) {
            Requirement::Required
        } else if conditional.contains(&key) {
            Requirement::Conditional
        } else {
            Requirement::Optional
        };
        let entry = d.entry(&scope, key).ok();
        let mapping = d.actions_mapping(&scope, key);
        let mut issues = Vec::new();
        if let Some(entry) = entry {
            issues.extend(
                expiry::assess(def, entry, today)
                    .0
                    .into_iter()
                    .filter_map(|state| match state {
                        Expiry::Invalid => Some(State::Invalid),
                        Expiry::Expired => Some(State::Expired),
                        Expiry::Soon => Some(State::Soon),
                        _ => None,
                    }),
            );
        } else if requirement != Requirement::Optional {
            issues.push(State::Missing);
        }
        let expires = entry.and_then(|entry| {
            NaiveDate::parse_from_str(&entry.expires, "%Y-%m-%d")
                .ok()
                .map(|date| date.to_string())
        });
        if requirement != Requirement::Optional
            || expires.is_some()
            || !issues.is_empty()
            || mapping.is_some()
        {
            items.push(Item {
                key: def.key.clone(),
                name: def.name.clone(),
                guide: def.guide.clone(),
                requirement,
                present: entry.is_some(),
                issues,
                expires,
                actions_name: mapping.map(|mapping| mapping.name.clone()),
            });
        }
    }
    Channel {
        scope,
        project: project.into(),
        items,
    }
}

pub fn overview(d: &Document, today: NaiveDate) -> Overview {
    let mut channels = Vec::new();
    for project in &d.projects {
        for target in &project.targets {
            for env in ENVS {
                channels.push(channel(
                    d,
                    Scope {
                        project: project.id,
                        target: target.clone(),
                        env: env.into(),
                    },
                    &project.name,
                    today,
                ));
            }
        }
    }
    Overview {
        as_of: today.to_string(),
        channels,
    }
}
